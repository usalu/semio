"""🎙️ Records the compiler and linker calls of the component crate while a build runs, with the loose objects they name, so that one replaced crate can be linked again later.
usage: python3 -I record-calls.py OUT_DIR [MARKER]; polls until it is terminated. macOS only (KERN_PROCARGS2): `ps` mangles non-ASCII paths."""
import ctypes, hashlib, json, os, shutil, signal, struct, sys, time

out, marker = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "semio_hub_bim_component"
libc = ctypes.CDLL(None, use_errno=True)

def sysctl(*mib, size=1 << 20):
    name, buffer, length = (ctypes.c_int * len(mib))(*mib), ctypes.create_string_buffer(size), ctypes.c_size_t(size)
    return buffer.raw[:length.value] if libc.sysctl(name, len(mib), buffer, ctypes.byref(length), None, 0) == 0 else b""

def call(pid):
    raw = sysctl(1, 49, pid)
    if len(raw) < 4:
        return None
    count = struct.unpack("i", raw[:4])[0]
    _, _, rest = raw[4:].partition(b"\0")
    parts = [part.decode("utf-8", "surrogateescape") for part in rest.lstrip(b"\0").split(b"\0")]
    keep = ("CARGO_", "RUSTC", "OUT_DIR=", "PATH=", "TMPDIR=")
    return parts[:count], [item for item in parts[count:] if item.startswith(keep) and "TOKEN" not in item.split("=")[0]]

def processes():
    return [int(line) for line in os.popen("ps -axo pid=").read().split() if int(line) != os.getpid()]

def save(pid):
    found = call(pid)
    if not found or not found[0] or not any(tool in os.path.basename(found[0][0]) for tool in ("rustc", "wasm-component-ld", "rust-lld", "wasm-ld")) or not any(marker in item for item in found[0]):
        return
    argv, env = found
    key = hashlib.sha256("\0".join(argv).encode("utf-8", "surrogateescape")).hexdigest()[:16]
    folder = os.path.join(out, key)
    if os.path.exists(folder):
        return
    os.makedirs(folder + "/loose")
    expanded = []
    for item in argv:
        if item.startswith("@") and os.path.isfile(item[1:]):
            expanded += open(item[1:], encoding="utf-8", errors="surrogateescape").read().splitlines()
        else:
            expanded.append(item)
    loose = {}
    for item in expanded[1:]:
        if item.endswith((".o", ".a", ".rlib", ".exp")) and os.path.isfile(item) and ("/rustc" in item or item.endswith(".o")):
            copy = "%03d-%s" % (len(loose), os.path.basename(item))
            shutil.copyfile(item, folder + "/loose/" + copy)
            loose[item] = copy
    with open(folder + "/call.json", "w", encoding="utf-8", errors="surrogateescape") as handle:
        json.dump({"pid": pid, "argv": argv, "expanded": expanded, "env": env, "loose": loose}, handle, ensure_ascii=False, indent=1)
    print("[calls] recorded", os.path.basename(argv[0]), key, len(expanded), "arguments,", len(loose), "loose objects", flush=True)

running = True
def stop(*_):
    global running
    running = False
signal.signal(signal.SIGTERM, stop)
os.makedirs(out, exist_ok=True)
while running:
    for pid in processes():
        try:
            save(pid)
        except OSError as error:
            print("[calls] pid", pid, "not recorded:", error, flush=True)
    time.sleep(1)
