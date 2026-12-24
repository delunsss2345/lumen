use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn isolated_runner_survives_timeout_and_runs_the_remaining_tests() {
    // Space and apostrophe in the path exercise both Windows argv forwarding
    // and the existing Unix shell quoting. Give the runner its own temp/lock dir.
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = Fixture(std::env::temp_dir().join(format!("t262 '{}' {stamp}", std::process::id())));
    let tests = root.0.join("test");
    let tmp = root.0.join("tmp");
    fs::create_dir_all(&tests).unwrap();
    fs::create_dir(&tmp).unwrap();
    fs::create_dir(root.0.join("harness")).unwrap();
    let passing = "/*---\nflags: [raw]\n---*/\nif (1 + 1 !== 2) throw Error('unexpected');";
    fs::write(tests.join("a-pass.js"), passing).unwrap();
    fs::write(
        tests.join("b-timeout.js"),
        "/*---\nflags: [raw]\n---*/\nwhile (true) {}",
    )
    .unwrap();
    fs::write(tests.join("c-pass.js"), passing).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_test262-runner"))
        .args(["a-pass.js", "b-timeout.js", "c-pass.js"])
        .current_dir(&root.0)
        .env("TEST262", &root.0)
        .env("TMPDIR", &tmp)
        .env("TEMP", &tmp)
        .env("TMP", &tmp)
        .env("T262_WORKERS", "1")
        .env("T262_TIMEOUT_SECS", "3")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("timed out"),
        "{stdout}\n{stderr}"
    );
    let summary = fs::read_to_string(root.0.join("test262-report/summary.json")).unwrap();
    assert!(
        summary.contains(r#""total": { "pass": 2, "fail": 1, "skip": 0 }"#),
        "{stdout}\n{stderr}\n{summary}"
    );
}
