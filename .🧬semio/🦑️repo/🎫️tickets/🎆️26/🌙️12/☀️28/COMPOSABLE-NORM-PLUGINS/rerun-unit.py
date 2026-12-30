"""🔁 Runs one failed unit of the running cargo again through the same compiler wrapper, with the messages in a file so that nothing of them is cut.

usage: rerun-unit.py <log> <crate_name> <cargo pid> <package folder> <output folder>
"""
import ctypes, os, re, shlex, struct, subprocess, sys

def environment(pid):
    libc = ctypes.CDLL(None, use_errno=True)
    size = ctypes.c_size_t(1 << 20)
    data = ctypes.create_string_buffer(size.value)
    if libc.sysctl((ctypes.c_int * 3)(1, 49, pid), 3, data, ctypes.byref(size), None, 0): raise OSError(ctypes.get_errno())
    raw = data.raw[:size.value]
    count = struct.unpack("i", raw[:4])[0]
    parts = raw[4:].split(b"\0", 1)[1].lstrip(b"\0").split(b"\0")
    return dict(entry.decode().split("=", 1) for entry in parts[count:] if b"=" in entry)

log, crate, pid, package, output = sys.argv[1:6]
text = open(log, encoding="utf8", errors="replace").read()
line = [row for row in text.splitlines() if "process didn't exit successfully" in row and f"--crate-name {crate} " in row][-1]
command = shlex.split(line[line.index("`") + 1:line.rindex("`")])
os.makedirs(output, exist_ok=True)
command[command.index("--out-dir") + 1] = output
values = environment(int(pid))
for name in ("CARGO_MAKEFLAGS", "MAKEFLAGS", "MFLAGS"): values.pop(name, None)
name = crate.replace("_", "-")
values.update(CARGO_MANIFEST_DIR=os.path.abspath(package), CARGO_MANIFEST_PATH=os.path.join(os.path.abspath(package), "Cargo.toml"), CARGO_PKG_NAME=name, CARGO_CRATE_NAME=crate, CARGO_PKG_VERSION="0.1.0", CARGO=values.get("CARGO", "cargo"))
with open(os.path.join(output, "stderr.txt"), "wb") as errors, open(os.path.join(output, "stdout.txt"), "wb") as out:
    status = subprocess.run(command, cwd="🌎️hub", env=values, stdout=out, stderr=errors, stdin=subprocess.DEVNULL).returncode
print("exit", status, "arguments", len(command))
