"""🔭️ Read-only census of the release build: locked metadata and unit graph of every Cargo pass, no compilation. Run: python3 -I release-plan-probe.py <out.json>"""
import json, os, re, shutil, subprocess, sys
ROOT = "/Users/ueli/Documents/semio"
TOOLS = os.path.expanduser("~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin")
ENV = dict(os.environ, CARGO_HOME=ROOT + "/.cache/b/r/m/cargo/home", RUSTC=TOOLS + "/rustc", RUSTC_WRAPPER="", RUSTC_BOOTSTRAP="1", CARGO_TARGET_DIR=sys.argv[1] + ".target")

def cargo(*args, lock=None):
    mode = ["--locked"] if lock is None else ["-Z", "lockfile-path", "--config", "resolver.lockfile-path=" + json.dumps(lock, ensure_ascii=False)]
    done = subprocess.run([TOOLS + "/cargo", *args, *mode, "--offline"], cwd=ROOT, env=ENV, capture_output=True, text=True)
    return done.returncode, done.stdout, done.stderr

def graph(manifest, target, packages, lock=None):
    args = ["build", "--manifest-path", manifest, "--profile", "release", "--unit-graph", "-Z", "unstable-options"]
    if target: args += ["--target", target]
    for name in packages: args += ["-p", name]
    code, out, err = cargo(*args, lock=lock)
    if code: return {"error": err.strip().splitlines()[-12:]}
    units = [u for u in json.loads(out)["units"] if u["mode"] != "run-custom-build"]
    keys = [(u["pkg_id"], u["target"]["name"], u["platform"] or "host", tuple(u["features"]), u["mode"]) for u in units]
    return {"units": keys}

project = json.load(open(ROOT + "/🏢️semio-tech/🎡️play/📋️project.json"))
passes = project["targets"]["build"]["metadata"]["semio"]["release"]["passes"]
names = {}
for base in ("🌎️hub", "✏️s/🔌️plugins"):
    for folder, dirs, files in os.walk(os.path.join(ROOT, base)):
        dirs[:] = [d for d in dirs if d not in ("node_modules", "target")]
        if folder.endswith("🧩️component/📦️packages/🦀️rust") and "Cargo.toml" in files:
            text = open(os.path.join(folder, "Cargo.toml")).read()
            name = re.search(r'(?m)^name\s*=\s*"([^"]+)"', text).group(1)
            declared = re.search(r'(?ms)^\[package\.metadata\.component\].*?^package\s*=\s*"([^"]+)"', text)
            names[name] = declared.group(1) if declared else ""
report = []
for item in passes:
    manifest = item["workspace"]
    code, out, err = cargo("metadata", "--manifest-path", manifest, "--format-version=1")
    row = {"workspace": manifest, "components": item["components"], "locked": code == 0}
    lock = None
    if code:
        row["lockError"] = err.strip().splitlines()[:3]
        live = os.path.join(ROOT, os.path.dirname(manifest), "Cargo.lock")
        lock = os.path.join(sys.argv[1] + ".locks", str(len(report)), "Cargo.lock")
        os.makedirs(os.path.dirname(lock), exist_ok=True)
        shutil.copyfile(live, lock)
        before = open(live, "rb").read()
        code, out, err = cargo("metadata", "--manifest-path", manifest, "--format-version=1", lock=lock)
        assert open(live, "rb").read() == before
        row["resolvedOffline"] = code == 0
    if code:
        row["error"] = err.strip().splitlines()[-6:]
    else:
        meta = json.loads(out)
        members = {p["name"]: p for p in meta["packages"] if p["name"] in names}
        picked = {}
        for component in item["components"]:
            hits = [n for n, p in members.items() if re.fullmatch(r"semio[:-](hub-)?" + re.escape(component) + r"(-component)?", names[n] or n)]
            if not hits: hits = [n for n in members if n in (f"semio-hub-{component}-component", f"semio-s-plugin-{component}-component", f"semio-s-{component}-component", f"semio-{component}-component")]
            if hits: picked[component] = hits[0]
        row["packages"] = picked
        row["unmatched"] = [c for c in item["components"] if c not in picked]
        row["candidates"] = sorted(members)[:80] if row["unmatched"] else []
        if picked: row.update(graph(manifest, "wasm32-wasip2", sorted(picked.values()), lock))
    report.append(row)
    print(manifest, row["locked"], row.get("resolvedOffline"), row.get("error", [""])[-1][:150], len(row.get("packages", {})), len(row.get("units", [])), row.get("unmatched"), file=sys.stderr, flush=True)
json.dump(report, open(sys.argv[1], "w"))

jobs = {}
for job in project["targets"]["build"]["metadata"]["semio"]["release"]["jobs"]:
    manifest = os.path.join(job["root"], "Cargo.toml")
    if "cargo" not in job["policies"] or not os.path.isfile(os.path.join(ROOT, manifest)):
        continue
    name = re.search(r'(?m)^name\s*=\s*"([^"]+)"', open(os.path.join(ROOT, manifest)).read()).group(1)
    found = graph(manifest, None if job["target"] == "host" else job["target"], [name])
    if "error" in found:
        folder = os.path.join(ROOT, job["root"])
        while not os.path.isfile(os.path.join(folder, "Cargo.lock")):
            folder = os.path.dirname(folder)
        lock = os.path.join(sys.argv[1] + ".locks", job["id"], "Cargo.lock")
        os.makedirs(os.path.dirname(lock), exist_ok=True)
        shutil.copyfile(os.path.join(folder, "Cargo.lock"), lock)
        stale = os.path.relpath(folder, ROOT) + ": " + found["error"][-1][:200]
        found = dict(graph(manifest, None if job["target"] == "host" else job["target"], [name], lock), staleLock=stale)
        print("job", job["id"], "stale lock", stale[:120], file=sys.stderr)
    jobs[job["id"]] = found
    print("job", job["id"], name, job["target"], len(found.get("units", [])), found.get("error", [""])[-1][:150], file=sys.stderr, flush=True)
json.dump(jobs, open(sys.argv[1] + ".jobs.json", "w"))
