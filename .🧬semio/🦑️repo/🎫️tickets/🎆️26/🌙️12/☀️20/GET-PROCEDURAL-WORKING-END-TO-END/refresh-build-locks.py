"""🔏️ Refreshes only the lock files our checks and the component build read, one after another: the hub, the brep and draw extensions first, then the other flow and playbook extensions. Prints one line per workspace.
Usage: python3 refresh-build-locks.py [<workspace folder>...]"""
import glob, hashlib, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"}
extensions = [os.path.relpath(os.path.dirname(path), root) for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.toml") for path in glob.glob(os.path.join(glob.escape(root), pattern))]
first = ["🌎️hub", *(folder for end in ("📐️brep", "🖍️draw") for folder in extensions if folder.endswith(end))]


def digest(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else None


failed = 0
for folder in sys.argv[1:] or [*first, *sorted(set(extensions) - set(first))]:
    lock = os.path.join(root, folder, "Cargo.lock")
    before = digest(lock)
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "update", "--workspace", "--manifest-path", os.path.join(root, folder, "Cargo.toml")]
    done = subprocess.run(command, cwd=root, env=environment, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")
    state = "unchanged" if digest(lock) == before else "refreshed"
    if done.returncode:
        failed += 1
        state = f"FAILED {done.returncode}: " + next((line for line in (done.stdout + done.stderr).splitlines() if line.startswith("error")), "see the run")[:200]
    print(f"{folder}: {state}", flush=True)
sys.exit(1 if failed else 0)
