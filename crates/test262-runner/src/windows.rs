//! Windows process isolation for test262 workers, using only the platform API.
//! A Job object limits committed memory and terminates its members when the
//! orchestrator's last handle closes. A start byte prevents the worker from
//! executing tests before the parent has successfully assigned it to that job.

use std::ffi::c_void;
use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::process::{Child, Command, Stdio};

const JOB_OBJECT_LIMIT_PROCESS_MEMORY: u32 = 0x100;
const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
const SYNCHRONIZE: u32 = 0x0010_0000;
const WAIT_OBJECT_0: u32 = 0;
const ERROR_INVALID_PARAMETER: i32 = 87;
const START: u8 = 1;

#[repr(C)]
#[derive(Default)]
struct BasicLimitInformation {
    per_process_user_time_limit: i64,
    per_job_user_time_limit: i64,
    limit_flags: u32,
    minimum_working_set_size: usize,
    maximum_working_set_size: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

#[repr(C)]
#[derive(Default)]
struct ExtendedLimitInformation {
    basic: BasicLimitInformation,
    io_info: [u64; 6], // IO_COUNTERS: operation and transfer counts, all ULONGLONG.
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> RawHandle;
    fn SetInformationJobObject(job: RawHandle, class: i32, info: *const c_void, len: u32) -> i32;
    fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> RawHandle;
    fn WaitForSingleObject(handle: RawHandle, milliseconds: u32) -> u32;
}

pub(super) struct WorkerJob(OwnedHandle);

impl WorkerJob {
    fn new(memory_limit: usize) -> io::Result<Self> {
        // SAFETY: null attributes creates a non-inheritable handle; null name
        // creates a new, unnamed job. The returned non-null handle is owned here.
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        let limits = ExtendedLimitInformation {
            basic: BasicLimitInformation {
                limit_flags: JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                ..Default::default()
            },
            process_memory_limit: memory_limit,
            ..Default::default()
        };
        // SAFETY: limits has the C layout of JOBOBJECT_EXTENDED_LIMIT_INFORMATION;
        // the pointer is valid for the supplied length throughout the call.
        let result = unsafe {
            SetInformationJobObject(
                handle.as_raw_handle(),
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                (&limits as *const ExtendedLimitInformation).cast(),
                std::mem::size_of_val(&limits) as u32,
            )
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }

    fn attach(&self, child: &Child) -> io::Result<()> {
        // SAFETY: the borrowed process and job handles remain live for this call.
        let result =
            unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle()) };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

pub(super) fn spawn_guarded(
    command: &mut Command,
    memory_limit: usize,
) -> io::Result<(Child, WorkerJob)> {
    let job = WorkerJob::new(memory_limit)?;
    let mut child = command.stdin(Stdio::piped()).spawn()?;
    let start = job.attach(&child).and_then(|()| {
        child
            .stdin
            .take()
            .expect("piped worker stdin")
            .write_all(&[START])
    });
    if let Err(err) = start {
        // Never let an unassigned worker proceed. Dropping its pipe before killing
        // also wakes the waiting child if termination is racing with its exit.
        drop(child.stdin.take());
        let _ = child.kill();
        let _ = child.wait();
        return Err(err);
    }
    Ok((child, job))
}

pub(super) fn await_start() {
    let mut marker = [0u8];
    if std::io::stdin().read_exact(&mut marker).is_err() || marker != [START] {
        std::process::exit(2);
    }
}

pub(super) fn pid_alive(pid: u32) -> bool {
    // SAFETY: requests a non-inheritable process handle with permission to wait.
    let raw = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if raw.is_null() {
        // Only a definitely invalid PID may be treated as stale. In particular,
        // access denied for a live process must not release the instance lock.
        return io::Error::last_os_error().raw_os_error() != Some(ERROR_INVALID_PARAMETER);
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    // SAFETY: valid owned process handle, with no blocking wait.
    unsafe { WaitForSingleObject(handle.as_raw_handle(), 0) != WAIT_OBJECT_0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
        fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
    }

    fn wait_bounded(child: &mut Child) -> std::process::ExitStatus {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("guarded worker did not exit");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    // Do not execute this subprocess entrypoint during ordinary test discovery.
    #[test]
    fn worker_probe() {
        let Ok(mode) = std::env::var("LUMEN_T262_JOB_TEST") else {
            return;
        };
        await_start();
        if mode == "hold" {
            loop {
                std::thread::sleep(Duration::from_secs(1));
            }
        }
        // SAFETY: NULL selects the address; reserve+commit read/write memory.
        // Release a successful unexpected allocation before reporting failure.
        let alloc = |size| unsafe { VirtualAlloc(std::ptr::null_mut(), size, 0x3000, 4) };
        let small = alloc(4096);
        assert!(!small.is_null());
        assert_ne!(unsafe { VirtualFree(small, 0, 0x8000) }, 0);
        let large = alloc(128 * 1024 * 1024);
        if !large.is_null() {
            let _ = unsafe { VirtualFree(large, 0, 0x8000) };
            panic!("job did not enforce the committed-memory limit");
        }
    }

    fn probe(mode: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "windows::tests::worker_probe", "--nocapture"])
            .env("LUMEN_T262_JOB_TEST", mode);
        command
    }

    #[test]
    fn process_memory_ceiling() {
        // Allow the process's normal startup, but not a 128 MiB extra commit.
        let (mut child, _job) = spawn_guarded(&mut probe("allocate"), 96 * 1024 * 1024).unwrap();
        assert!(wait_bounded(&mut child).success());
    }

    #[test]
    fn worker_dies_when_job_closes() {
        let (mut child, job) = spawn_guarded(&mut probe("hold"), 96 * 1024 * 1024).unwrap();
        assert!(pid_alive(child.id()));
        drop(job);
        assert!(!wait_bounded(&mut child).success());
        assert!(!pid_alive(child.id()));
    }

    #[test]
    fn closed_start_pipe_exits_without_work() {
        let mut child = probe("hold").stdin(Stdio::piped()).spawn().unwrap();
        drop(child.stdin.take());
        assert_eq!(wait_bounded(&mut child).code(), Some(2));
    }
}
