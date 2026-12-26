#!/usr/bin/env python3
"""🔎️ Checks one plugin component of live-next on this Mac without the hub workspace: python3 check-one.py <plugin> [request MB …]
State of 24 December 18:32: it checks some 580 of 850 crates of a plugin in ten minutes, then stops at heavy ones (semio-framework-kernel passes 780 MB; a workspace of the heavy ones alone gives other units, since `cargo metadata` merges host and target features). Useful for a first look; a full answer needs a request of about 1,800 MB or a worker.
It writes a workspace of its own (.cache/native-mcp/check-ws/<plugin>) that depends on the component's crates only and takes the versions of the hub's Cargo.lock; cargo then needs a few hundred MB instead of 1.5 GB. Each request is true: cargo's own peak is measured first, the rest is the limit rustc-gate.py enforces per compile; crates above it wait for the next, larger request. One compiler at a time; build folder models/b-check. Log: 🗑️generated/fleet/one-<plugin>-<MB>.log"""
import glob, json, os, re, shutil, subprocess, sys, time
from pathlib import Path

T = Path(__file__).resolve().parent
ROOT = next(p for p in T.parents if (p / ".cache").is_dir())
C = ROOT / ".cache/native-mcp"
N = C / "live-next"
plugin, requests = sys.argv[1], [int(x) for x in sys.argv[2:]] or [1020, 1300, 1600]
tool = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
manifest = next(m for m in glob.glob(f"{N}/🌎️hub/🧩️compositions/*/🧩️component/📦️packages/🦀️rust/Cargo.toml") if f'name = "semio-hub-{plugin}-component"' in Path(m).read_text(encoding="utf8"))
base = Path(manifest).parent
deps, hub = [], (N / "🌎️hub/Cargo.toml").read_text(encoding="utf8")
for line in re.split(r"^\[", Path(manifest).read_text(encoding="utf8").split("[dependencies]\n", 1)[1], flags=re.M)[0].splitlines():
    found = re.match(r"([\w-]+) = \{(.*)\}", line)
    if not found:
        continue
    name, body, home = found[1], found[2], base
    if "workspace = true" in body:
        body, home = body.replace("workspace = true", re.search(rf"^{re.escape(name)} = \{{(.*)\}}", hub, re.M)[1].strip()), N / "🌎️hub"
    deps.append(f"{name} = {{" + re.sub(r'path = "([^"]+)"', lambda m: f'path = "{os.path.normpath(home / m[1])}"', body) + "}")
W = C / "check-ws" / plugin
(W / "src").mkdir(parents=True, exist_ok=True)
(W / "Cargo.toml").write_text(f'[package]\nname = "semio-check-{plugin}"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n\n[lib]\npath = "{base}/../../🦀️.rs"\n\n[dependencies]\n' + "\n".join(deps) + "\n", encoding="utf8")
shutil.copyfile(N / "🌎️hub/Cargo.lock", W / "Cargo.lock")
env = {**os.environ, "PATH": f"{tool}:{os.environ['PATH']}", "RUSTC": f"{tool}/rustc", "CARGO_BUILD_RUSTC": f"{tool}/rustc", "CARGO_HOME": f"{C}/home", "RUSTC_WRAPPER": "", "CARGO_BUILD_RUSTC_WRAPPER": "", "CARGO_INCREMENTAL": "0", "CARGO_PROFILE_DEV_DEBUG": "0",
       "GATE_LOG": str(T / "🗑️generated/catalog/check-peaks.txt")}
Path(env["GATE_LOG"]).touch()
probe = subprocess.run(["/usr/bin/time", "-l", f"{tool}/cargo", "metadata", "--offline", "--format-version", "1", "--manifest-path", f"{W}/Cargo.toml"], cwd=N, env=env, capture_output=True, text=True)
if probe.returncode:
    sys.exit(probe.stderr[-1500:])
cargo = int(re.search(r"(\d+)\s+maximum resident", probe.stderr)[1]) // (1 << 20) * 5 // 4
print(plugin, "cargo itself", cargo, "MB", flush=True)
graph = json.loads(probe.stdout)
packages = {p["id"]: p for p in graph["packages"]}
features = {n["id"]: n["features"] for n in graph["resolve"]["nodes"]}
nodes = {n["id"]: n for n in graph["resolve"]["nodes"]}


def heavy_alone(names):
    """Compiles crates above the limit in a workspace of their own with the same versions and features, where cargo itself is small; the units are the same, so the plugin finds them done."""
    H = C / "check-ws" / f"{plugin}-heavy"
    (H / "src").mkdir(parents=True, exist_ok=True)
    (H / "src/lib.rs").write_text("")
    lines, specs, keep, queue = [], [], set(), []
    for name in names:
        for key, p in packages.items():
            if any(t["name"].replace("-", "_") == name.replace("-", "_") and {"lib", "rlib"} & set(t["kind"]) for t in p["targets"]):
                queue.append(key)
                specs += ["-p", f'{p["name"]}@{p["version"]}']
    while queue:
        key = queue.pop()
        if key not in keep:
            keep.add(key)
            queue += [d["pkg"] for d in nodes[key]["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])]
    for key in sorted(keep):
        p = packages[key]
        place = f'path = "{Path(p["manifest_path"]).parent}"' if p["source"] is None else f'version = "={p["version"]}"'
        wanted = [x for x in features[key] if x in p["features"]]
        lines.append(f'part{len(lines)} = {{ package = "{p["name"]}", {place}, default-features = false, features = {json.dumps(wanted)} }}')
    (H / "Cargo.toml").write_text('[package]\nname = "semio-check-heavy"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n\n[dependencies]\n' + "\n".join(lines) + "\n", encoding="utf8")
    shutil.copyfile(N / "🌎️hub/Cargo.lock", H / "Cargo.lock")
    log = T / f"🗑️generated/fleet/one-{plugin}-heavy.log"
    env.update(GATE_LIMIT_MB="780", GATE_ALLOW=" ".join(names))
    with open(log, "w", encoding="utf8") as out:
        code = subprocess.run(["repo", "capacity", "run", "--memory=1020", "--cpu=1", "--", f"{tool}/cargo", "-Zunstable-options", "-C", str(N), "check", "--offline", "--keep-going", "--jobs", "1", "--target", "wasm32-wasip2", *specs, "--manifest-path", f"{H}/Cargo.toml", "--target-dir", f"{C}/models/t-check", "--config", f'build.build-dir="{C}/models/b-check"'], cwd=ROOT, env=env, stdout=out, stderr=subprocess.STDOUT).returncode
    text = log.read_text(encoding="utf8", errors="replace")
    large, done = sorted(set(re.findall(r"rustc-gate: (\S+) passed", text))), len(re.findall(r"^ +Checking ", text, re.M))
    print(f"heavy ones alone: exit {code}, checked {done}, still too large {large}", flush=True)


request, before = requests[0], None
while True:
    limit = request - cargo - 120
    log = T / f"🗑️generated/fleet/one-{plugin}-{request}.log"
    for attempt in range(12):
        env.update(GATE_LIMIT_MB=str(limit), GATE_ALLOW="", RUSTC_WRAPPER=str(T / "rustc-gate.py"), CARGO_BUILD_RUSTC_WRAPPER=str(T / "rustc-gate.py"))
        with open(log, "a" if attempt else "w", encoding="utf8") as out:
            code = subprocess.run(["repo", "capacity", "run", f"--memory={request}", "--cpu=1", "--", f"{tool}/cargo", "-Zunstable-options", "-C", str(N), "check", "--offline", "--keep-going", "--jobs", "1", "--target", "wasm32-wasip2", "--manifest-path", f"{W}/Cargo.toml", "--target-dir", f"{C}/models/t-check", "--config", f'build.build-dir="{C}/models/b-check"'], cwd=ROOT, env=env, stdout=out, stderr=subprocess.STDOUT).returncode
        if code != 143:
            break
        print(f"{request} MB: ended by the memory guard, going on in 60 s from what is done", flush=True)
        time.sleep(60)
    text = log.read_text(encoding="utf8", errors="replace")
    heavy = sorted(set(re.findall(r"rustc-gate: (\S+)", text)))
    red = sorted({x for x in re.findall(r"could not compile `([^`]+)`", text)} - {h.replace("_", "-") for h in heavy})
    done, errors = len(re.findall(r"^ +Checking ", text, re.M)), len(re.findall(r"^error.E", text, re.M))
    print(f"{request} MB: exit {code}, checked {done}, errors {errors}, heavy {heavy}, red {red}", flush=True)
    if code == 0 or not heavy or heavy == before:
        sys.exit(code)
    before = heavy
    heavy_alone(heavy)
