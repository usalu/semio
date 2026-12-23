"""🎣️ Records the exact argv, directory and Cargo environment of the next large test compiler call, for one replay with other codegen settings."""
import ctypes, json, os, re, struct, subprocess, sys, time

libc = ctypes.CDLL(None)


def procargs(pid):
    size = ctypes.c_size_t(1 << 20)
    buffer = ctypes.create_string_buffer(size.value)
    name = (ctypes.c_int * 3)(1, 49, pid)
    if libc.sysctl(name, 3, buffer, ctypes.byref(size), None, 0):
        return None
    raw = buffer.raw[: size.value]
    count = struct.unpack("i", raw[:4])[0]
    rest = raw[4:]
    rest = rest[rest.index(b"\0") :].lstrip(b"\0")
    parts = rest.split(b"\0")
    return [p.decode() for p in parts[:count]], [p.decode(errors="replace") for p in parts[count:] if p]


out, wanted, until = sys.argv[1], re.compile(sys.argv[2]), time.time() + float(sys.argv[3])
while time.time() < until:
    for line in subprocess.run(["ps", "axwwo", "pid=,comm="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        pid, _, command = line.strip().partition(" ")
        if not command.strip().endswith("/rustc"):
            continue
        found = procargs(int(pid))
        if not found:
            continue
        argv, env = found
        if "--test" in argv and "--crate-name" in argv and wanted.fullmatch(argv[argv.index("--crate-name") + 1]):
            keep = dict(row.split("=", 1) for row in env if re.match(r"(CARGO|RUSTC|RUSTFLAGS|OUT_DIR|SEMIO_BUILD|DYLD_)[A-Z0-9_]*=", row) and "TOKEN" not in row.split("=")[0])
            cwd = subprocess.run(["lsof", "-a", "-p", pid, "-d", "cwd", "-Fn"], capture_output=True, text=True, errors="replace").stdout
            json.dump({"argv": argv, "env": keep, "cwd": next((row[1:] for row in cwd.splitlines() if row.startswith("n")), None)}, open(out, "w"), ensure_ascii=False, indent=1)
            print(argv[argv.index("--crate-name") + 1])
            sys.exit(0)
    time.sleep(3)
sys.exit(1)
