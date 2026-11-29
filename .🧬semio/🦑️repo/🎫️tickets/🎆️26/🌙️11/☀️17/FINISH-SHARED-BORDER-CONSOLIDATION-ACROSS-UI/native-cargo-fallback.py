"""🧯 Read the selected macOS Cargo process and resume its warm target."""

import ctypes
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import time


def invocation(pid):
    key = (ctypes.c_int * 3)(1, 49, pid)
    libc = ctypes.CDLL(None, use_errno=True)
    limit = ctypes.c_int()
    limit_size = ctypes.c_size_t(ctypes.sizeof(limit))
    if libc.sysctlbyname(b"kern.argmax", ctypes.byref(limit), ctypes.byref(limit_size), None, 0):
        raise OSError(ctypes.get_errno(), "Could not determine the permitted argument size")
    size = ctypes.c_size_t(limit.value)
    data = ctypes.create_string_buffer(size.value)
    if libc.sysctl(key, len(key), data, ctypes.byref(size), None, 0):
        raise OSError(ctypes.get_errno(), "Could not read the selected Cargo invocation")
    raw = data.raw[:size.value]
    argc = struct.unpack_from("i", raw)[0]
    executable, rest = raw[4:].split(b"\0", 1)
    fields = rest.lstrip(b"\0").split(b"\0")
    args = [os.fsdecode(value) for value in fields[:argc]]
    env = {
        os.fsdecode(name): os.fsdecode(value)
        for field in fields[argc:] if b"=" in field
        for name, value in [field.split(b"=", 1)]
    }
    cwd = subprocess.check_output(["/usr/sbin/lsof", "-a", "-d", "cwd", "-p", str(pid), "-Fn"], text=True)
    directory = Path(next(line[1:] for line in cwd.splitlines() if line.startswith("n")))
    return Path(os.fsdecode(executable)), args, env, directory


def process_exists(pid):
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False


def main():
    mode, pid_text = sys.argv[1:3]
    pid = int(pid_text)
    cargo, args, env, cwd = invocation(pid)
    if cargo.name != "cargo" or "test" not in args or "semio-renderer-wgpu-shell-tests-chrome-5" not in args:
        raise SystemExit("The selected process is not this ticket's native Cargo suite.")
    if len(sys.argv) > 3:
        build = Path(sys.argv[3]).resolve()
        target = build / "target"
    else:
        build = Path(env["CARGO_BUILD_BUILD_DIR"])
        target = Path(env["CARGO_TARGET_DIR"])
    wrappers = [name for name in env if name in {"RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"}]
    print(f"Cargo source: {cwd}\nBuild directory: {build}\nTarget directory: {target}", flush=True)
    print("Environment wrapper keys: " + ", ".join(wrappers), flush=True)
    print(f"Cargo options: {sum(arg.startswith('-') for arg in args[1:])}, config overrides: {args.count('--config')}", flush=True)
    if mode == "inspect":
        return
    print("Captured the native invocation. Waiting for the managed Cargo process to exit.", flush=True)
    end = time.monotonic() + 180
    while process_exists(pid):
        if time.monotonic() > end:
            raise SystemExit("The managed Cargo process still owns the lane.")
        time.sleep(1)
    if not all(path.is_dir() for path in (cwd, target, build)):
        raise SystemExit("The sealed source or warm output directory became unavailable.")
    for key in wrappers:
        env.pop(key, None)
    env["RUSTC_WRAPPER"] = ""
    env["RUSTC_WORKSPACE_WRAPPER"] = ""
    env["CARGO_BUILD_RUSTC_WRAPPER"] = ""
    env["CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"] = ""
    env["CARGO_BUILD_JOBS"] = "2"
    env["CARGO_BUILD_BUILD_DIR"] = str(build)
    env["CARGO_TARGET_DIR"] = str(target)
    env.pop("CARGO_MAKEFLAGS", None)
    env.pop("MAKEFLAGS", None)
    cmd = [str(cargo)]
    rest = iter(args[1:])
    excluded = ("build.rustc-wrapper=", "build.rustc-workspace-wrapper=", "build.build-dir=", "build.target-dir=")
    for arg in rest:
        if arg in {"-j", "--jobs", "--target-dir"}:
            next(rest)
        elif arg == "--config":
            value = next(rest)
            if not value.startswith(excluded):
                cmd.extend((arg, value))
        elif not arg.startswith(("-j", "--jobs=", "--target-dir=") + tuple("--config=" + key for key in excluded)):
            cmd.append(arg)
    at = cmd.index("test") + 1
    cmd[at:at] = ["--jobs", "2", "--target-dir", str(target), "--config", "build.build-dir=" + json.dumps(str(build))]
    print("Starting the native suite on the existing build and target directories.", flush=True)
    os.chdir(cwd)
    os.execve(cargo, cmd, env)


if __name__ == "__main__":
    main()
