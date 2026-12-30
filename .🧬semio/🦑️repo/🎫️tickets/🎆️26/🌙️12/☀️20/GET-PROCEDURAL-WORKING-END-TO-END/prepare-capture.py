"""📸️ The whole preparation of one capture under one capacity grant: the hub lock and the extension locks of the live tree, then `check-from-capture.py capture` (module and manifest checks, lock gate on the live tree, copy, the same checks on the copy). Stops at the first step that fails. The capture is named in 🗑️generated/capture.json; setting capture-root stays with the caller.
Usage: repo capacity run --memory=600 --cpu=2 -- python3 prepare-capture.py [--despite=<part of a path>...]"""
import json, os, subprocess, sys, time

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"}


def step(name, command):
    print(f"[prepare-capture] {time.strftime('%H:%M:%S')} {name}", flush=True)
    code = subprocess.run(command, cwd=root, env=environment, stdin=subprocess.DEVNULL).returncode
    if code:
        sys.exit(f"[prepare-capture] {time.strftime('%H:%M:%S')} {name} failed with exit {code}")


step("root, framework, plugin and hub locks of the live tree", [sys.executable, "-I", os.path.join(here, "refresh-build-locks.py"), ".", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile", "🧰️framework", "✏️s", "🌎️hub"])
extensions = sorted(os.path.relpath(os.path.join(root, "✏️s/🔌️plugins", owner, "🧩️extensions", name), root) for owner in ("🌊️flow", "📖️playbook") for name in os.listdir(os.path.join(root, "✏️s/🔌️plugins", owner, "🧩️extensions")) if os.path.exists(os.path.join(root, "✏️s/🔌️plugins", owner, "🧩️extensions", name, "Cargo.toml")))
step("extension locks of the live tree", [sys.executable, "-I", os.path.join(here, "refresh-build-locks.py"), *extensions])
step("source limits of every crate the components compile", [sys.executable, "-I", os.path.join(here, "source-limits.py"), root])
step("capture", [sys.executable, os.path.join(here, "check-from-capture.py"), "capture", "🧰️framework", *sys.argv[1:]])
with open(os.path.join(here, "🗑️generated", "capture.json"), encoding="utf-8") as record:
    identifier = os.path.basename(json.load(record)["root"])
open(os.path.join(here, "🗑️generated", "locks-resolved-" + identifier), "w").close()
print(f"[prepare-capture] {time.strftime('%H:%M:%S')} done: {identifier}, marked as lock-resolved for the build", flush=True)
