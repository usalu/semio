"""🧪️ usage: norm-tests.py <norm> <part+part|.> [<test filter>] builds the chosen test packages of one norm workspace of ~/norm-frozen and runs the binaries; env JOBS GRANT KIND FLOOR."""
import glob, json, os, re, shutil, signal, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

HOME = os.path.expanduser("~")
TICKET = os.path.dirname(os.path.abspath(__file__))
LOGS = f"{TICKET}/🗑️generated/rustB"
REPOSITORY = TICKET[:TICKET.index("/.🧬semio/")]
OUT = f"{HOME}/norm-proof"
TOOLCHAIN = f"{HOME}/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
BUILD, TARGET = f"{OUT}/b/build", f"{OUT}/b/target"
ENVIRONMENT = dict(os.environ, CARGO_HOME=f"{OUT}/cargo-home", PATH=f"{TOOLCHAIN}/bin:{HOME}/.cargo/bin:{os.environ['PATH']}:{os.path.dirname(max(glob.glob(f'{HOME}/Library/Caches/semio/runtimes/bun/*/bun'), key=os.path.getmtime))}",
    RUSTC=f"{TOOLCHAIN}/bin/rustc", RUSTC_WRAPPER="", CARGO_BUILD_RUSTC=f"{TOOLCHAIN}/bin/rustc", CARGO_BUILD_RUSTC_WRAPPER="", CARGO_NET_OFFLINE="true", CARGO_BUILD_BUILD_DIR=BUILD,
    CARGO_INCREMENTAL="0", SEMIO_BUILD_MODE="prototype", CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0", CARGO_PROFILE_DEV_SPLIT_DEBUGINFO="off", SEMIO_WORKSPACE_ROOT=REPOSITORY)

def say(*words):
    print(time.strftime("%T"), *words, flush=True)

def free():
    return shutil.disk_usage(HOME).free // 1000000

norm, parts, only = sys.argv[1], sys.argv[2].split("+"), sys.argv[3:]
only += ["reachable_by_touch"] if "window" in only else []
stem = f"en{norm}" if norm.isdigit() else norm
plugin = f"{HOME}/norm-frozen/✏️s/🔌️plugins/📕️norm"
root = plugin if norm == "shared" else glob.glob(f"{plugin}/🗿️artifacts/*{stem}")[0]
os.makedirs(LOGS, exist_ok=True)
lock = f"{OUT}/locks/{norm}/q/Cargo.lock"
os.makedirs(os.path.dirname(lock), exist_ok=True)
shutil.copy(f"{root}/Cargo.lock", lock)
side = ["-Zlockfile-path", "--config", f'resolver.lockfile-path="{lock}"']
cargo = f"{TOOLCHAIN}/bin/cargo"
subprocess.run([cargo, "metadata", *side, "--offline", "--format-version", "1"], cwd=root, env=ENVIRONMENT, capture_output=True, check=True)
meta = json.loads(subprocess.run([cargo, "metadata", *side, "--offline", "--no-deps", "--format-version", "1"], cwd=root, env=ENVIRONMENT, capture_output=True, text=True, check=True).stdout)
packages = {p["manifest_path"]: p for p in meta["packages"]}
chosen = []
for part in parts:
    pattern = part[1:] if part.startswith("^") else re.escape(part[1:]) if part.startswith("~") else f"semio-s-artifact-norm-{stem}" + ("" if part == "." else f"-{part}(-.*)?")
    found = [p for p in packages.values() if re.fullmatch(pattern, p["name"]) and not re.search("-(proto|graphql|typescript|json-schema)$", p["name"])]
    if part == "!editor":
        found = [p for p in packages.values() if re.fullmatch(f"semio-s-artifact-norm-{stem}(-.*)?", p["name"]) and not re.search("-editor($|-)|-(proto|graphql|typescript|json-schema)$", p["name"])]
    if not found:
        sys.exit(f"no package for {part}")
    chosen += [p for p in found if p not in chosen]
calculation = {"semio-s-plugin-norm-mechanics", "semio-s-plugin-norm-mechanics-applied"} | {p["name"] for p in packages.values() if re.match(rf"semio-s-artifact-norm-{stem}-(checks|kernel|masonry|inferences)", p["name"])}
grant = int(os.environ.get("GRANT", "2000"))
if grant > 4000:
    sys.exit(f"a grant of {grant} MB can never start here; at most 4000 MB")
command = ["repo", "capacity", "run", f"--memory={grant}", f"--cpu={os.environ.get('JOBS', '3')}", "--language=en", "--", "nice", "-n", "5", cargo, "test", *side,
    *[a for name in sorted(calculation) for a in ("--config", f'profile.dev.package."{name}".opt-level=2')], "--no-run", "-j", os.environ.get("JOBS", "3"), "--target-dir", TARGET,
    *[a for p in chosen for a in ("-p", p["name"])], os.environ.get("KIND", "--all-targets"), "--no-fail-fast", "--locked",
    *(["--features", "semio-framework-value/testkit"] if any(d["name"] == "semio-framework-value" for p in chosen for d in p["dependencies"]) else []), *(["--features", os.environ["FEATURES"]] if os.environ.get("FEATURES") else []), "--message-format=json-render-diagnostics"]
mode = os.environ.get("RUN", "all")
if mode == "check":
    command = command[:command.index(cargo)] + [cargo, "check", *side, "--workspace", "--lib", "--keep-going", "-j", os.environ.get("JOBS", "3"), "--target-dir", TARGET, "--locked", "--message-format=short"]
if mode != "only":
    with open(f"{LOGS}/build-{norm}.json", "w") as out, open(f"{LOGS}/build-{norm}.txt", "w") as err:
        process = subprocess.Popen(command, cwd=root, env=ENVIRONMENT, stdout=out, stderr=err, start_new_session=True)
        while process.poll() is None:
            time.sleep(4)
            if free() < int(os.environ.get("FLOOR", "16000")):
                say(norm, "disk floor reached, ending the build")
                os.killpg(process.pid, signal.SIGTERM)
                process.wait()
binaries = []
for line in open(f"{LOGS}/build-{norm}.json", errors="replace"):
    if line.startswith("{"):
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable") and message["profile"]["test"]:
            package = packages[message["manifest_path"]]
            binaries.append((package, message["target"]["name"], os.path.dirname(message["manifest_path"]), message["executable"]))
report = open(f"{LOGS}/build-{norm}.txt", errors="replace").read()
errors = [l for l in report.splitlines() if re.match(r"error(\[|:)", l)]
say(norm, "BUILT", "earlier" if mode == "only" else process.returncode, "binaries", len(binaries), "errors", len(errors), "free", free(), " | ".join(errors[:4])[:600])
if mode == "check":
    say(norm, "CHECK", process.returncode, "errors", len([l for l in report.splitlines() if ": error" in l]), "free", free())
    print("\n".join(dict.fromkeys(l for l in report.splitlines() if ": error" in l or l.startswith("error"))), flush=True)
    sys.exit()
if mode != "only" and process.returncode:
    sys.exit(report[-1500:])

def run(binary):
    package, target, directory, executable = binary
    path = f"{LOGS}/test-{norm}-{os.path.basename(executable)}.txt"
    env = dict(ENVIRONMENT, CARGO_MANIFEST_DIR=directory, CARGO_PKG_NAME=package["name"], CARGO_PKG_VERSION=package["version"], RUST_MIN_STACK="67108864", DYLD_FALLBACK_LIBRARY_PATH=f"{BUILD}/debug/deps:{TOOLCHAIN}/lib")
    with open(path, "w") as out:
        try:
            code = subprocess.run(["nice", "-n", "5", executable, *only], cwd=directory, env=env, stdout=out, stderr=subprocess.STDOUT, timeout=1800).returncode
        except subprocess.TimeoutExpired:
            code = "TIMEOUT"
    text = open(path, errors="replace").read()
    counts = [(int(a), int(b)) for a, b in re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed", text, re.M)]
    if code != 0:
        say(norm, "ran", package["name"], target, code, re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M)[:20])
    return code, sum(a for a, _ in counts), sum(b for _, b in counts)

if mode == "build":
    sys.exit()
with ThreadPoolExecutor(int(os.environ.get("PARALLEL", "4"))) as pool:
    results = list(pool.map(run, binaries))
say(norm, "DONE passed", sum(r[1] for r in results), "failed", sum(r[2] for r in results), "abnormal", [r[0] for r in results if r[0] not in (0, 101)], "free", free())
