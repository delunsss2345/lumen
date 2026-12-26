// node:path — posix and win32 implementations; the default export follows the host platform.

function makePath(sep, isWin) {
  const isAbs = isWin
    ? (p) => /^([a-zA-Z]:[\\/]|[\\/][\\/]|[\\/])/.test(p)
    : (p) => p.startsWith("/");

  function normalizeArray(parts, allowAboveRoot) {
    const res = [];
    for (const p of parts) {
      if (p === "" || p === ".") continue;
      if (p === "..") {
        if (res.length && res[res.length - 1] !== "..") res.pop();
        else if (allowAboveRoot) res.push("..");
      } else {
        res.push(p);
      }
    }
    return res;
  }

  const splitRe = isWin ? /[\\/]+/ : /\/+/;

  // ---- matchesGlob ------------------------------------------------------------------------------
  // Minimatch-compatible subset: *, ?, [...] (with ! / ^ negation), {a,b}, and ** as a whole
  // segment. Like Node (windowsPathsNoEscape), backslashes in the PATTERN are separators, not
  // escapes; wildcards don't match a leading dot; ** never crosses a dot segment and, when
  // trailing, must match at least one segment. Braces spanning a '/' are not supported.
  const GLOBSTAR = Symbol("globstar");
  const escRe = (ch) => (".*+?^${}()|[]\\".includes(ch) ? "\\" + ch : ch);

  function segToRegExp(seg) {
    let re = "";
    let braceDepth = 0;
    let i = 0;
    while (i < seg.length) {
      const c = seg[i];
      if (c === "*") { re += "[^/]*"; i++; continue; }
      if (c === "?") { re += "[^/]"; i++; continue; }
      if (c === "[") {
        const close = seg.indexOf("]", i + 2); // first ']' is literal when the class would be empty
        if (close < 0) { re += "\\["; i++; continue; }
        let cls = seg.slice(i + 1, close);
        let neg = false;
        if (cls[0] === "!" || cls[0] === "^") { neg = true; cls = cls.slice(1); }
        re += "[" + (neg ? "^" : "") + cls.replace(/[\\\]^]/g, "\\$&") + "]";
        i = close + 1;
        continue;
      }
      if (c === "{" && /^[^}]*,[^}]*}/.test(seg.slice(i + 1))) { braceDepth++; re += "(?:"; i++; continue; }
      if (c === "}" && braceDepth > 0) { braceDepth--; re += ")"; i++; continue; }
      if (c === "," && braceDepth > 0) { re += "|"; i++; continue; }
      re += escRe(c);
      i++;
    }
    return new RegExp("^" + (seg[0] === "." ? "" : "(?!\\.)") + re + "$");
  }

  function matchSegs(pSegs, pi, gSegs, gi) {
    while (gi < gSegs.length) {
      const g = gSegs[gi];
      if (g === GLOBSTAR) {
        if (gi === gSegs.length - 1) {
          if (pi >= pSegs.length) return false; // trailing ** needs something to match
          for (; pi < pSegs.length; pi++) if (pSegs[pi].startsWith(".")) return false;
          return true;
        }
        for (let k = pi; k <= pSegs.length; k++) {
          if (matchSegs(pSegs, k, gSegs, gi + 1)) return true;
          if (k < pSegs.length && pSegs[k].startsWith(".")) break;
        }
        return false;
      }
      if (pi >= pSegs.length || !g.test(pSegs[pi])) return false;
      pi++;
      gi++;
    }
    return pi === pSegs.length;
  }

  function pathString(value, name = "path") {
    if (typeof value !== "string") {
      const error = new TypeError('The "' + name + '" argument must be of type string');
      error.code = "ERR_INVALID_ARG_TYPE";
      throw error;
    }
    return value;
  }

  function winRoot(p, lexical = false) {
    const unc = /^[\\/]{2}([^\\/]+)[\\/]+([^\\/]+)[\\/]?/.exec(p);
    // Namespace markers are devices themselves. Only parsing treats the
    // following component as part of the literal root.
    if (unc && !lexical && (unc[1] === "." || unc[1] === "?")) {
      return { device: "\\\\" + unc[1], root: p.slice(0, 4), absolute: true };
    }
    if (unc) return { device: "\\\\" + unc[1] + "\\" + unc[2], root: unc[0], absolute: true };
    const drive = /^[a-zA-Z]:/.test(p) ? p.slice(0, 2) : "";
    const absolute = isAbs(p);
    return { device: drive, root: p.slice(0, drive.length + (absolute ? 1 : 0)), absolute };
  }

  function winParts(p) {
    const { root } = winRoot(p, true);
    const tail = p.slice(root.length).replace(/[\\/]+$/, "");
    const i = Math.max(tail.lastIndexOf("/"), tail.lastIndexOf("\\"));
    return { root, dir: i < 0 ? root : root + tail.slice(0, i), base: tail.slice(i + 1) };
  }

  const path = {
    sep,
    delimiter: isWin ? ";" : ":",
    isAbsolute(p) { return isAbs(pathString(p)); },
    normalize(p) {
      pathString(p);
      if (p.length === 0) return ".";
      const { device, root, absolute } = winRoot(p);
      p = p.slice(root.length);
      const trailing = p.endsWith("/") || (isWin && p.endsWith("\\"));
      let parts = normalizeArray(p.split(splitRe), !absolute).join(sep);
      if (!parts && !absolute) parts = ".";
      if (parts && trailing) parts += sep;
      // A relative path must stay relative even if removing ".." exposes a drive.
      if (!absolute && !device && (/^[a-zA-Z]:/.test(parts) || /:([\\/]|$)/.test(p))) {
        return "." + sep + parts;
      }
      return device + (absolute ? sep : "") + parts;
    },
    join(...args) {
      const paths = args.filter((a, i) => pathString(a, "paths[" + i + "]") !== "");
      if (!paths.length) return ".";
      let joined = paths.join(sep);
      // Joining a root with another separator must not create a UNC share.
      if (isWin && !/^[\\/]{2}[^\\/]/.test(paths[0])) {
        joined = joined.replace(/^[\\/]{2,}/, sep);
      }
      return path.normalize(joined);
    },
    resolve(...args) {
      let device = "";
      let absolute = false;
      let tail = "";
      for (let i = args.length - 1; i >= -1; i--) {
        let p = i < 0 ? process.cwd() : pathString(args[i], "paths[" + i + "]");
        if (!p) continue;
        // Windows keeps a separate working directory for each drive.
        if (i < 0 && device) {
          p = process.env["=" + device] || p;
          const cwdDevice = winRoot(p).device;
          if (cwdDevice && cwdDevice.toLowerCase() !== device.toLowerCase()) p = device + sep;
        }
        const part = winRoot(p);
        if (part.device) {
          if (device && device.toLowerCase() !== part.device.toLowerCase()) continue;
          device = device || part.device;
        }
        if (!absolute) {
          tail = p.slice(part.root.length) + sep + tail;
          absolute = part.absolute;
        }
        if (absolute && device) break;
      }
      const parts = normalizeArray(tail.split(splitRe), !absolute).join(sep);
      return device + (absolute ? sep : "") + parts || ".";
    },
    dirname(p) {
      return winParts(pathString(p)).dir || ".";
    },
    basename(p, ext) {
      pathString(p);
      if (ext !== undefined) pathString(ext, "suffix");
      if (p === ext) return "";
      let base;
      if (isWin) {
        const parts = p.replace(/^[a-zA-Z]:/, "").split(splitRe).filter(Boolean);
        base = parts.length ? parts[parts.length - 1] : "";
      } else {
        base = __node.pathBasenamePosix(p);
      }
      if (ext && ext.length <= p.length && ext.length > base.length && ext.endsWith(base)) {
        const end = p.replace(isWin ? /[\\/]+$/ : /\/+$/, "").length;
        if (!base) return isWin ? p.replace(/^[a-zA-Z]:/, "") : p;
        return p.slice(end - base.length);
      }
      if (ext && base.endsWith(ext) && base !== ext) base = base.slice(0, -ext.length);
      return base;
    },
    extname(p) {
      const base = path.basename(p);
      const i = base.lastIndexOf(".");
      return i <= 0 || base === ".." ? "" : base.slice(i);
    },
    parse(p) {
      pathString(p);
      if (isWin) {
        const { root, dir, base } = winParts(p);
        const dot = base.lastIndexOf(".");
        const ext = dot <= 0 || base === ".." ? "" : base.slice(dot);
        return { root, dir, base, ext, name: base.slice(0, base.length - ext.length) };
      }
      const root = p.startsWith("/") ? "/" : "";
      const tail = p.replace(/\/+$/, "");
      const i = tail.lastIndexOf("/");
      const dir = i > 0 ? tail.slice(0, i) : root;
      const base = tail.slice(i + 1);
      const ext = tail === "/.." ? "." : path.extname(base);
      return { root, dir, base, ext, name: base.slice(0, base.length - ext.length) };
    },
    format(obj) {
      if (!obj || typeof obj !== "object" || Array.isArray(obj)) {
        const error = new TypeError('The "pathObject" argument must be of type object');
        error.code = "ERR_INVALID_ARG_TYPE";
        throw error;
      }
      const dir = obj.dir || obj.root || "";
      const ext = obj.ext ? String(obj.ext) : "";
      const base = obj.base || (obj.name || "") + (ext && !ext.startsWith(".") ? "." : "") + ext;
      if (!dir) return base;
      return dir === obj.root ? dir + base : dir + sep + base;
    },
    relative(from, to) {
      from = path.resolve(pathString(from, "from"));
      to = path.resolve(pathString(to, "to"));
      if (from === to || (isWin && from.toLowerCase() === to.toLowerCase())) return "";
      if (!isWin && typeof from === "string" && typeof to === "string")
        return __node.pathRelativePosix(from, to);
      const fromParts = from.split(splitRe).filter(Boolean);
      const toParts = to.split(splitRe).filter(Boolean);
      let i = 0;
      while (i < fromParts.length && i < toParts.length && fromParts[i].toLowerCase() === toParts[i].toLowerCase()) i++;
      if (!i && fromParts.length && toParts.length) {
        // Node compares the first component without leading separators. A
        // complete string prefix is distinct from two different devices.
        const a = fromParts.join(sep).toLowerCase();
        const target = toParts.join(sep);
        const b = target.toLowerCase();
        if (b.startsWith(a)) return a.length === 2 ? target.slice(2) : ".." + target;
        if (!a.startsWith(b)) return to;
        if (b.length === 2) {
          return a.length <= 3 ? "" : a.slice(4).split(sep).map(() => "..").join(sep);
        }
        return fromParts.map(() => "..").join(sep) + target;
      }
      // A share root retains its final separator when reached from its host.
      if (i === fromParts.length && to.endsWith(sep) && i < toParts.length && i > 0) {
        return toParts.slice(i).join(sep) + sep;
      }
      if (i && i === fromParts.length && i === toParts.length) {
        return ".." + sep + toParts[i - 1];
      }
      const up = fromParts.slice(i).map(() => "..");
      return [...up, ...toParts.slice(i)].join(sep);
    },
    matchesGlob(p, pattern) {
      if (typeof p !== "string") throw new TypeError('The "path" argument must be of type string');
      if (typeof pattern !== "string") throw new TypeError('The "pattern" argument must be of type string');
      const gSegs = pattern.replace(/\\/g, "/").split("/").map((s) => (s === "**" ? GLOBSTAR : segToRegExp(s)));
      const pSegs = (isWin ? p.replace(/\\/g, "/") : p).split("/");
      return matchSegs(pSegs, 0, gSegs, 0);
    },
    toNamespacedPath(p) {
      if (!isWin || typeof p !== "string" || !p) return p;
      const resolved = path.resolve(p);
      if (resolved.length <= 2) return p;
      if (/^\\\\[^?.]/.test(resolved)) return "\\\\?\\UNC\\" + resolved.slice(2);
      if (/^[a-zA-Z]:\\/.test(resolved)) return "\\\\?\\" + resolved;
      return resolved;
    },
  };
  path._makeLong = path.toNamespacedPath; // legacy alias Node still exports
  return path;
}

const posix = makePath("/", false);
// These lexical operations need no JS callbacks. Keep their public wrappers and names
// while avoiding arrays of path segments and intermediate JS strings on each call.
Object.assign(posix, {
  normalize(p) { return __node.pathNormalizePosix(p); },
  join(...paths) { return __node.pathJoinPosix(...paths); },
  resolve(...paths) { return __node.pathResolvePosix(...paths); },
  dirname(p) { return __node.pathDirnamePosix(p); },
});
const win32 = makePath("\\", true);
posix.posix = posix;
posix.win32 = win32;
win32.posix = posix;
win32.win32 = win32;

const isWindows = os_platform_is_win();
__builtins.set("path", isWindows ? win32 : posix);
// `path.posix` / `path.win32` are also require-able as their own submodules — the *same* objects,
// so `require('path/posix') === require('path').posix`.
__builtins.set("path/posix", posix);
__builtins.set("path/win32", win32);

function os_platform_is_win() {
  // __os.info() is available (os.js runs after this file? no — before). Use the raw op.
  return __os.info().platform === "win32";
}
