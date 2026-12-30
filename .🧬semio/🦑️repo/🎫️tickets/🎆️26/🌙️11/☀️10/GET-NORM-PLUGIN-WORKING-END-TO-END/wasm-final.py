"""🔗️ Links the final unit of a wasm cargo build with rustc and without the repo wrapper, whose blanket seed of 6,144 MB for every wasm cdylib never fits this machine. See wasm-final.sh."""
import ctypes, glob, json, os, re, shutil, signal, struct, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
LIVE = os.path.abspath(HERE + "/../../../../../../..")
GENERATED = HERE + "/🗑️generated"
TREE = os.environ.get("SITE_TREE", os.path.expanduser("~/norms-web"))


def arguments_of(pid):
    """🔎️ The argument vector and environment of a running process."""
    system, size = ctypes.CDLL(None), ctypes.c_size_t(0)
    name = (ctypes.c_int * 3)(1, 49, pid)
    if system.sysctl(name, 3, None, ctypes.byref(size), None, 0): return None
    buffer = ctypes.create_string_buffer(size.value)
    if system.sysctl(name, 3, buffer, ctypes.byref(size), None, 0): return None
    raw = buffer.raw[: size.value]
    count = struct.unpack("i", raw[:4])[0]
    rest = raw[4:]
    parts = rest[rest.index(b"\0"):].lstrip(b"\0").split(b"\0")
    environment = {}
    for part in parts[count:]:
        if not part: break
        key, _, value = part.decode(errors="surrogateescape").partition("=")
        environment[key] = value
    return [part.decode(errors="surrogateescape") for part in parts[:count]], environment


def family(root):
    """👪️ The process and everything it started."""
    children = {}
    for line in subprocess.run(["ps", "-axo", "pid=,ppid="], capture_output=True, text=True).stdout.split("\n"):
        if line.split(): children.setdefault(int(line.split()[1]), []).append(int(line.split()[0]))
    found, waiting = [], [root]
    while waiting:
        pid = waiting.pop(); found.append(pid); waiting += children.get(pid, [])
    return found


def final_unit(pid):
    """🎯️ The wrapper process of the primary package's cdylib link, with where it runs."""
    for member in family(pid):
        read = arguments_of(member)
        if not read: continue
        argv, environment = read
        if len(argv) > 2 and argv[1] == "rustc" and "--crate-name" in argv and "cdylib" in argv and environment.get("CARGO_PRIMARY_PACKAGE") == "1" and any(word.startswith("--emit") and "link" in word for word in argv):
            where = subprocess.run(["lsof", "-a", "-p", str(member), "-d", "cwd", "-Fn"], capture_output=True).stdout.decode()
            return member, {"argv": argv, "env": environment, "cwd": [line[1:] for line in where.splitlines() if line.startswith("n")]}
    return None


def build_folder(captured):
    out = captured["argv"][captured["argv"].index("--out-dir") + 1]
    return re.match(r"(.*/isolated/[^/]+/b)/", out)[1]


def cloned(folder):
    """🪞️ A clone of the isolated build folder, which the repo removes when cargo ends; clones share their blocks."""
    keep = os.path.join(LIVE, ".cache/b/r/m/u/site-keep", os.path.basename(os.path.dirname(folder)))
    shutil.rmtree(keep, ignore_errors=True); os.makedirs(os.path.dirname(keep), exist_ok=True)
    subprocess.run(["cp", "-c", "-R", folder, keep], check=True)
    return keep


def captured_from(cargo):
    """🎣️ Runs cargo through the repo until its final unit appears, holds it, clones what it needs and ends cargo."""
    booked = ["repo", "capacity", "run", "--memory=" + os.environ.get("WASM_MEMORY", "2000"), "--cpu=2", "--language=en", "--", "repo", "cargo", "--store=isolated", "--configuration=release", "--parallelism=" + os.environ.get("WASM_PARALLELISM", "2"), "--language=en", "--", *cargo]
    process = subprocess.Popen(booked, cwd=LIVE, start_new_session=True, stdin=subprocess.DEVNULL)
    try:
        while process.poll() is None:
            found = final_unit(process.pid)
            if found:
                member, captured = found
                os.kill(member, signal.SIGSTOP)
                captured["keep"] = cloned(build_folder(captured))
                return captured
            if shutil.disk_usage(TREE).free < 15.5e9: sys.exit("[wasm-final] below 15.5 GB free, ending")
            time.sleep(0.3)
        sys.exit(process.returncode or "[wasm-final] cargo ended before its final unit was seen; if the package is already linked, nothing is left to do")
    finally:
        members = family(process.pid)
        for member in members:
            for sent in (signal.SIGTERM, signal.SIGCONT):
                try: os.kill(member, sent)
                except ProcessLookupError: pass


def replaced(captured):
    """🔁️ The captured call against the clone, for the real compiler."""
    old, keep = build_folder(captured), captured["keep"]
    words = [word.replace(old, keep) for word in captured["argv"][2:] if not word.startswith(("--error-format", "--json"))]
    dropped = ("RUSTC_WRAPPER", "RUSTC", "MAKEFLAGS", "CARGO_MAKEFLAGS", "SEMIO_BUILD_BROKER", "RUSTC_WORKSPACE_WRAPPER")
    environment = {key: value.replace(old, keep) for key, value in captured["env"].items() if key not in dropped}
    toolchain = sorted(glob.glob(os.path.expanduser("~/.rustup/toolchains/" + environment.get("RUSTUP_TOOLCHAIN", "nightly-2026-07-20") + "*/bin/rustc")))[0]
    return [toolchain, *words], environment


def main():
    if sys.argv[1] == "--compile":
        row = json.load(open(sys.argv[2]))
        os.chdir(row["cwd"]); os.execve(row["argv"][0], row["argv"], row["env"])
    began = time.time()
    if sys.argv[1] == "--captured":
        captured, cargo = json.load(open(sys.argv[2])), sys.argv[3:]
    else:
        cargo = sys.argv[1:]
        captured = captured_from(cargo)
    os.makedirs(GENERATED, exist_ok=True)
    argv, environment = replaced(captured)
    crate = argv[argv.index("--crate-name") + 1]
    call = f"{GENERATED}/final-{crate}.json"
    json.dump({"argv": argv, "env": environment, "cwd": captured["cwd"][0]}, open(call, "w"))
    booked = ["repo", "capacity", "run", "--memory=" + os.environ.get("FINAL_MEMORY", "2800"), "--cpu=2", "--language=en", "--", "/usr/bin/time", "-l", sys.executable, "-I", os.path.abspath(__file__), "--compile", call]
    started = time.time()
    done = subprocess.run(booked, cwd=LIVE, capture_output=True, text=True, errors="replace", stdin=subprocess.DEVNULL)
    text = done.stdout + done.stderr
    peaks = {name: int(value) >> 20 for value, name in re.findall(r"(\d+)\s+(maximum resident set size|peak memory footprint)", text)}
    if done.returncode:
        print("\n".join(line for line in text.splitlines() if "error" in line.lower() or "capacity" in line)[-4000:])
    out = argv[argv.index("--out-dir") + 1]
    made = [path for path in glob.glob(f"{out}/{crate}*.wasm")]
    if not done.returncode and made and "--target-dir" in cargo:
        target = argv[argv.index("--target") + 1]
        place = os.path.join(cargo[cargo.index("--target-dir") + 1], target, "release")
        os.makedirs(place, exist_ok=True); shutil.copyfile(made[0], f"{place}/{crate}.wasm"); made = [f"{place}/{crate}.wasm"]
        shutil.rmtree(captured["keep"], ignore_errors=True); os.remove(call)
    print(f"[wasm-final] {crate} exit {done.returncode} link seconds {time.time() - started:.0f} total seconds {time.time() - began:.0f} peak MB {peaks} bytes {os.path.getsize(made[0]) if made else 0} {made[0] if made else ''}")
    sys.exit(done.returncode)


main()
