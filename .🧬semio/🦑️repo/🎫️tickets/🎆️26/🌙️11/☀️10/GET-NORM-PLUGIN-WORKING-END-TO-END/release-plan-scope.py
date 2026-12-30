"""🪚️ Read-only: unit graph with edges of the smallest release scope (five Norm components and the release jobs), per component, and what group B of the build pause changes. Run: python3 -I release-plan-scope.py <out.json>"""
import json, os, re, shutil, subprocess, sys
ROOT = "/Users/ueli/Documents/semio"
TOOLS = os.path.expanduser("~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin")
ENV = dict(os.environ, CARGO_HOME=ROOT + "/.cache/b/r/m/cargo/home", RUSTC=TOOLS + "/rustc", RUSTC_WRAPPER="", RUSTC_BOOTSTRAP="1", CARGO_TARGET_DIR=sys.argv[1] + ".target")

def graph(name, manifest, target, packages):
    folder = os.path.join(ROOT, os.path.dirname(manifest))
    while not os.path.isfile(os.path.join(folder, "Cargo.lock")):
        folder = os.path.dirname(folder)
    lock = os.path.join(sys.argv[1] + ".locks", name, "Cargo.lock")
    os.makedirs(os.path.dirname(lock), exist_ok=True)
    shutil.copyfile(os.path.join(folder, "Cargo.lock"), lock)
    args = [TOOLS + "/cargo", "build", "--manifest-path", manifest, "--profile", "release", "--unit-graph", "-Z", "unstable-options", "-Z", "lockfile-path", "--config", "resolver.lockfile-path=" + json.dumps(lock, ensure_ascii=False), "--offline"]
    if target: args += ["--target", target]
    for package in packages: args += ["-p", package]
    done = subprocess.run(args, cwd=ROOT, env=ENV, capture_output=True, text=True)
    print(name, done.returncode, done.stderr.strip().splitlines()[-1:] if done.returncode else "", file=sys.stderr, flush=True)
    return json.loads(done.stdout)["units"] if done.returncode == 0 else None

def named(manifest):
    return re.search(r'(?m)^name\s*=\s*"([^"]+)"', open(os.path.join(ROOT, manifest)).read()).group(1)

parts = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"]
five = ["semio-hub-%s-component" % p for p in parts]
out = {name: graph(name, "🌎️hub/Cargo.toml", "wasm32-wasip2", [package]) for name, package in zip(parts, five)}
out["five"] = graph("five", "🌎️hub/Cargo.toml", "wasm32-wasip2", five)
for job in json.load(open(ROOT + "/🏢️semio-tech/🎡️play/📋️project.json"))["targets"]["build"]["metadata"]["semio"]["release"]["jobs"]:
    manifest = os.path.join(job["root"], "Cargo.toml")
    if "cargo" in job["policies"] and os.path.isfile(os.path.join(ROOT, manifest)):
        out["job:" + job["id"]] = graph("job:" + job["id"], manifest, None if job["target"] == "host" else job["target"], [named(manifest)])
json.dump(out, open(sys.argv[1], "w"))
