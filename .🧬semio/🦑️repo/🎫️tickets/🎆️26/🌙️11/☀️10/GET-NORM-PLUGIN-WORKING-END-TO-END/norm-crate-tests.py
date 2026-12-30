"""🧪️ Builds and runs the tests of single crates of one norm from live without cargo, on the base of norm-typecheck.py: the same sources, libraries, manifests and errors, but rustc links.
usage (through norm-crate-tests.sh): norm-crate-tests.py <scratch folder> <norm> libraries <crate …> | tests <crate> [test filter …] | booking <crate>
`libraries` gathers the files and builds what the crates need, `tests` builds and runs the test programs of one crate, `booking` prints the MB to book for it.
NORM_PROBE names a file of tests that is appended to the unit tests of the first crate, in the scratch copy only.
exit code: 0 all passed, 1 a failure or a compile error, 3 no result."""
import ctypes, json, os, re, signal, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH, NORM, STAGE, *REST = sys.argv[1:]
source = open(HERE + "/norm-typecheck.py", encoding="utf-8").read().rstrip()
assert source.endswith("\nmain()")
sys.argv = ["norm-typecheck.py", SCRATCH, NORM]
exec(compile(source[: -len("main()")], HERE + "/norm-typecheck.py", "exec"))

PEAKS = HERE + "/🗑️generated/crate-tests-memory.json"
LARGE = ("root", "editor", "viewer", "mutations", "examples")
SHARED = os.path.dirname(ARTIFACTS)
LIMIT, SLOW, SHOWN = 1800, 20, 200 if os.environ.get("NORM_PROBE") else 14
OUTSIDE = ("node_modules", "target", ".cache", "__pycache__")
os.environ.update(RUST_MIN_STACK="67108864", SEMIO_BUILD_MODE="prototype", TMPDIR=SCRATCH)


class Memory(threading.Thread):
    """🧠️ The largest memory that this step and all its processes really held together (physical footprint); the resident size would also count the mapped libraries, which the system can drop at any time."""

    def __init__(self):
        super().__init__(daemon=True)
        self.system, self.peak = ctypes.CDLL("/usr/lib/libproc.dylib"), 0
        self.start()

    def held(self, process):
        usage = (ctypes.c_uint64 * 64)()
        own = usage[9] if self.system.proc_pid_rusage(process, 4, ctypes.byref(usage)) == 0 else 0
        children = (ctypes.c_int * 256)()
        return own + sum(self.held(children[at]) for at in range(max(0, self.system.proc_listchildpids(process, children, ctypes.sizeof(children)))))

    def run(self):
        while True:
            self.peak = max(self.peak, self.held(os.getpid()) >> 20)
            time.sleep(0.1)


class Stopped(Exception):
    pass


def run_is_starting():
    return time.time() - dated(HERE + "/🗑️generated/run-starting") < 480


def peaks():
    try: return json.load(open(PEAKS))
    except (OSError, ValueError): return {}


def noted(crate, megabytes):
    """📝️ Keeps the largest memory a crate needed, so that the next call books it."""
    known = peaks(); known[f"{NORM}-{crate}"] = megabytes
    with open(PEAKS + ".new", "w") as new: json.dump(known, new, indent=1, sort_keys=True)
    os.replace(PEAKS + ".new", PEAKS)


def booking(crate):
    """🧠️ The measured peak and a fifth, at first a guess."""
    known = peaks().get(f"{NORM}-{crate}")
    return max(700, int(known * 1.2)) if known else 1900


def data():
    """🗃️ The files that tests read while they run: everything of the norm in live that is no source, and the shared norm folder of the frozen tree."""
    base = next(name for name in os.listdir(os.path.join(LIVE, ARTIFACTS)) if name.endswith(NORM))
    for home, folder, wanted in ((LIVE, ARTIFACTS + "/" + base, lambda file: not file.endswith(".rs") and file != "Cargo.toml"), (FROZEN, SHARED, lambda file: True)):
        for directory, folders, files in os.walk(os.path.join(home, folder)):
            folders[:] = [name for name in folders if name not in OUTSIDE and os.path.join(directory, name) != os.path.join(FROZEN, ARTIFACTS)]
            for file in filter(wanted, files):
                path = os.path.join(directory, file); target = os.path.join(TREE, os.path.relpath(path, home))
                if os.path.lexists(target) or not os.path.isfile(path): continue
                os.makedirs(os.path.dirname(target), exist_ok=True)
                clonefile(path.encode(), target.encode(), 0)
    return ARTIFACTS + "/" + base


def as_selected(crates, roots):
    """🎚️ The features cargo switches on for the tests of `roots`: theirs with their dev-dependencies, and those of everything they need."""
    for crate in crates.values(): crate.features, crate.optional = set(), set()
    needed, changed = set(roots), True
    for name in roots:
        if "default" in crates[name].manifest.get("features", {}): crates[name].switch({"default"}, crates)
    while changed:
        changed = False
        for name in list(needed):
            for key, use in crates[name].externs("test" if name in roots else "lib").items():
                if use["package"] not in crates: continue
                if use["package"] not in needed: needed.add(use["package"]); changed = True
                target = crates[use["package"]]
                changed |= target.switch(use["features"] | ({"default"} if use["default"] and "default" in target.manifest.get("features", {}) else set()), crates)


class Builder(Checker):
    def adapted(self, command, kind, name):
        if run_is_starting(): raise Stopped("a norm run is starting; start again later")
        at = command.index("--emit"); out = command[at + 3]
        emitted = ["--crate-type", "rlib", "--emit", f"metadata={out},link={out[:-5]}rlib"] if kind == "lib" else ["--emit", "link=" + program(name)]
        command = command[: at - 2] + emitted + ["-C", "debuginfo=0", "-C", "codegen-units=16", "-Z", "no-parallel-backend"] + command[at + 4 :]
        linked = []
        for part in command:
            linked.append(part)
            library = part.split("=", 1)[-1][:-5] + "rlib"
            if len(linked) > 1 and linked[-2] == "--extern" and part.endswith(".rmeta") and os.path.isfile(library): linked += ["--extern", part.split("=", 1)[0] + "=" + library]
        return linked

    def library(self, package):
        crate = self.crates[package]
        if package not in self.state and os.path.isfile(f"{OUT}/lib{crate.name}.rlib"): self.state[package] = f"{OUT}/lib{crate.name}.rmeta"
        return super().library(package)


program = lambda name: f"{SCRATCH}/run-{name}"


def opened(crate, crates):
    """🚪️ The packages of the named crates."""
    names = [PREFIX if name == "root" else name if name.startswith(PREFIX) else f"{PREFIX}-{name}" for name in crate]
    if unknown := [name for name in names if name not in crates]: print("unknown crate " + ", ".join(unknown) + "; crates: " + " ".join(sorted(name[len(PREFIX) + 1:] or "root" for name in crates))); sys.exit(3)
    return names


def workspace(base, named):
    crates = crates_of(base)
    names = opened(named, crates)
    large = [PREFIX if name == "root" else f"{PREFIX}-{name}" for name in LARGE]
    as_selected(crates, [name for name in crates if (name in large) == any(name in large for name in names)])
    libraries = Libraries()
    if os.path.isfile(SCRATCH + "/chosen.json"):
        libraries.chosen = {key: tuple(value) for key, value in json.load(open(SCRATCH + "/chosen.json")).items()}
        libraries.names = {key.rsplit("-", 1)[0]: key for key in libraries.chosen}
    return names, Builder(crates, libraries)


def unbuilt(checker):
    for reason, names in checker.unchecked.items(): print(f"NOT BUILT, {reason}: {', '.join(names)}")


def libraries_stage():
    os.makedirs(OUT)
    gather()
    for marker in ("📋️build-owners.json", "📋️project.json", "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"): frozen(marker)
    base = data()
    follow([os.path.relpath(os.path.join(directory, file), TREE) for directory, _, files in os.walk(TREE) for file in files])
    with open(SCRATCH + "/base", "w") as file: file.write(base)
    names, checker = workspace(base, REST)
    if probe := os.environ.get("NORM_PROBE"):
        with open(os.path.join(checker.crates[names[0]].folder, "../../🧪️tests/🔬️unit/🦀️.rs"), "a", encoding="utf-8") as file: file.write("\n" + open(probe, encoding="utf-8").read())
    if not checker.libraries.chosen: print("NOT BUILT: the build folder holds no complete set of norm libraries; repeat after the next run"); sys.exit(3)
    for name in names:
        for key, use in checker.crates[name].externs("test").items():
            if use["package"] in checker.crates and use["package"] != name: checker.library(use["package"])
    json.dump(checker.libraries.chosen, open(SCRATCH + "/chosen.json", "w"))
    unbuilt(checker)
    if checker.targets: noted("libraries", memory.peak)
    print(f"libraries: {checker.targets} built, peak {memory.peak} MB", file=sys.stderr)
    sys.exit(1 if checker.errors else 0)


def executed(name, folder, filters):
    """🏃️ Runs a test program that may write into the scratch folder only; the output, how it ended and the seconds."""
    closed = "".join(f'(subpath "{path}")' for path in (LIVE, FROZEN))
    environment = {key: value for key, value in os.environ.items() if not key.startswith(("SEMIO_UPDATE", "SEMIO_VDI_REGEN"))}
    environment |= {"SEMIO_PYTHON": LIVE + "/.venv/bin/python", "PYTHONDONTWRITEBYTECODE": "1", "CARGO_MANIFEST_DIR": folder}
    log, started = open(SCRATCH + "/output", "w+b"), time.time()
    process = subprocess.Popen(["sandbox-exec", "-p", f"(version 1)(allow default)(deny file-write* {closed})", program(name), "--test-threads=1", "-Zunstable-options", "--report-time", *filters], stdout=log, stderr=log, stdin=subprocess.DEVNULL, cwd=folder, env=environment, start_new_session=True)
    while True:
        done, status, usage = os.wait4(process.pid, os.WNOHANG)
        if done: break
        if time.time() - started > LIMIT: os.killpg(process.pid, signal.SIGKILL); _, status, usage = os.wait4(process.pid, 0); break
        time.sleep(0.2)
    process.returncode = os.waitstatus_to_exitcode(status)
    log.seek(0)
    return log.read().decode(errors="replace"), process.returncode, time.time() - started


def judged(label, name, folder, filters):
    """⚖️ Runs one program, brings shared files it did not find from the frozen tree and runs it again, prints the result; whether all passed."""
    for _ in range(6):
        text, code, seconds = executed(name, folder, filters)
        missing = {os.path.relpath(os.path.normpath(path), TREE) for path in re.findall(re.escape(TREE) + r"/[^\s`'\":,)]+", text)}
        if code == 0 or not [path for path in missing if frozen(path)]: break
    total = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out", text)
    if total: print(f"{label}: {total[1]} passed, {total[2]} failed, {total[3]} ignored, {total[4]} filtered out in {seconds:.0f} s")
    else:
        last = re.findall(r"^test (\S+) \.\.\. ", text, re.M)
        ended = f"stopped after {LIMIT} s" if seconds > LIMIT else f"ended by signal {-code}" if code < 0 else f"ended with exit code {code}"
        print(f"{label}: NO RESULT, {ended}, last test {last[-1] if last else 'none'}: {text[-600:].strip()}")
    for test, message in re.findall(r"^---- (\S+) stdout ----\n(.*?)(?=^---- |^failures:\n|\Z)", text, re.M | re.S):
        lines = [line[:600] for line in message.strip().splitlines() if line.strip() and not line.startswith("note: run with")]
        print(f"FAILED {test}\n  " + "\n  ".join(line.replace(TREE + "/", "") for line in lines[:SHOWN]) + (f"\n  … {len(lines) - SHOWN} more lines" if len(lines) > SHOWN else ""))
    slow = [(float(took), test) for test, took in re.findall(r"^test (\S+) \.\.\. .*<([\d.]+)s>", text, re.M) if float(took) >= SLOW]
    if slow: print("slow: " + ", ".join(f"{test} {took:.0f} s" for took, test in sorted(slow, reverse=True)))
    sys.stdout.flush()
    return bool(total) and code == 0


def tests_stage():
    crate_name, *filters = REST
    base = open(SCRATCH + "/base").read()
    names, checker = workspace(base, [crate_name])
    crate = checker.crates[names[0]]
    targets = [("test", crate.name, crate.root, crate_name)] if crate.manifest.get("lib", {}).get("test", True) else []
    targets += [("integration", test.replace("-", "_"), root, f"{crate_name}/{test}") for test, root in crate.tests]
    passed = True
    for kind, name, root, label in targets:
        if kind == "integration" and not checker.library(crate.package) or not checker.compile(crate, kind, name, root): passed = False; continue
        passed = judged(label, name, crate.folder, filters) and passed
        os.remove(program(name))
    unbuilt(checker)
    noted(crate_name, memory.peak)
    print(f"{crate_name}: peak {memory.peak} MB")
    sys.exit(0 if passed else 3 if checker.unchecked and not checker.errors else 1)


if STAGE in ("libraries", "tests"): open(SCRATCH + "/started", "w").close()
memory = Memory()
try: {"libraries": libraries_stage, "tests": tests_stage, "booking": lambda: print(booking(REST[0])), "more": lambda: noted(REST[0], int(int(REST[1]) * 1.3))}[STAGE]()
except Stopped as reason: print(f"NO RESULT: {reason}"); sys.exit(3)
