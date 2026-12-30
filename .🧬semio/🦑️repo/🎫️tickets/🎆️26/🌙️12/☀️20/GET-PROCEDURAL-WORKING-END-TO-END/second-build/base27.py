"""🧱️ Seals the channel 27 base capture: a clone of the carried source copy (NEXT), plus the files the carried source left out that live still has, the two source fixes of the first build and resolved locks, sealed against the earlier capture FIRST and verified. Changes neither NEXT nor the live tree; compiles nothing. Usage: python3 base27.py ; prints the new root and writes it to base27.txt (KEEP=0 takes no left-out files from live, needed for a patched tree whose removals must stay; LOCKS=<workspace>,… refreshes only those; NEXT=<tree> RECORD=<file name> seals another tree the same way, e.g. the ported release tree into release27-sealed.txt).
@see ../second-build-plan.md
"""
import glob, hashlib, json, os, shutil, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
ticket = os.path.dirname(here)
root = os.path.abspath(os.path.join(ticket, *[".."] * 7))
home = os.path.expanduser("~/.l/3f08")
NEXT = os.environ.get("NEXT", os.path.join(home, "next27"))
FIRST = os.environ.get("FIRST", os.path.join(home, "c", "194f6609cf16"))
work = os.path.join(home, "c", f".base27-{os.getpid()}")
out = os.path.join(ticket, "🗑️generated", "second-build", os.path.splitext(os.environ.get("RECORD", "base27.txt"))[0])
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_BUILD_MODE": "prototype", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"}
skip = {"node_modules", ".git", ".cache", "target", "🗑️generated"}

entries = json.load(open(os.path.join(FIRST, ".snapshot.json"), encoding="utf-8"))["selection"]["entries"]
rows = {f[1]: f[2] for f in (line.rstrip("\n").split("\t") for line in open(os.path.join(FIRST, ".snapshot.rows"), encoding="utf-8")) if f[0] == "f"}


def files():
    found = {}
    for entry in entries:
        path = os.path.join(work, entry)
        if os.path.isfile(path):
            found[entry] = path
            continue
        for directory, names, members in os.walk(path):
            names[:] = [name for name in names if name not in skip]
            for member in members:
                file = os.path.join(directory, member)
                if not os.path.islink(file):
                    found[os.path.relpath(file, work)] = file
    return found


def run(command, cwd, log):
    with open(os.path.join(out, log), "w", encoding="utf-8") as target:
        done = subprocess.run(command, cwd=cwd, env=environment, stdin=subprocess.DEVNULL, stdout=target, stderr=subprocess.STDOUT)
    if done.returncode:
        sys.exit(f"[base27] exit {done.returncode}: {' '.join(command[:8])}; see {os.path.join(out, log)}")


os.makedirs(out, exist_ok=True)
try:
    subprocess.run(["cp", "-c", "-R", "-p", NEXT, work], check=True)
    subprocess.run(["chmod", "-R", "u+w", work], check=True)
    present = files()
    kept = [file for file in rows if file not in present and not set(file.split("/")) & skip and os.path.isfile(os.path.join(root, file)) and not os.path.exists(os.path.join(work, file))]
    if os.environ.get("KEEP") == "0":
        kept = []
    for file in kept:
        os.makedirs(os.path.dirname(os.path.join(work, file)), exist_ok=True)
        shutil.copyfile(os.path.join(root, file), os.path.join(work, file))
    print(f"[base27] {len(kept)} file(s) taken from live that the carried source left out", flush=True)
    for fix in ("fix-notice-retirement.py", "fix-operator-fault-notice.py"):
        done = subprocess.run([sys.executable, "-I", os.path.join(ticket, fix), work, work], capture_output=True, text=True, errors="replace")
        print(f"[base27] {fix}: {'applied' if done.returncode == 0 else 'NOT applied: ' + done.stderr.strip().splitlines()[-1][:300]}", flush=True)
    extensions = sorted(os.path.relpath(os.path.dirname(path), work) for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.toml") for path in glob.glob(os.path.join(glob.escape(work), pattern)))
    for number, workspace in enumerate(os.environ["LOCKS"].split(",") if os.environ.get("LOCKS") else [".", "🧰️framework", "🌎️hub", "✏️s", *extensions]):
        if os.path.exists(os.path.join(work, workspace, "Cargo.lock")):
            run(["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "update", "--workspace", "--manifest-path", os.path.join(work, workspace, "Cargo.toml")], root, f"base27-lock-{number}.log")
            print(f"[base27] lock {workspace}", flush=True)
    present = files()
    listed = sorted({file for file, path in present.items() if rows.get(file) != hashlib.sha256(open(path, "rb").read()).hexdigest()} | {file for file in rows if file not in present and not set(file.split("/")) & skip})
    names = os.path.join(out, "base27.files")
    open(names, "w", encoding="utf-8").write("".join(file + "\n" for file in listed))
    print(f"[base27] {len(listed)} file(s) differ from {os.path.basename(FIRST)}", flush=True)
    bun = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))[0]
    sealed = subprocess.run([bun, os.path.join(ticket, "derive-capture.ts"), FIRST, "@" + names], cwd=work, env=environment, capture_output=True, text=True)
    if sealed.returncode:
        sys.exit(f"[base27] not sealed (exit {sealed.returncode}): " + sealed.stderr[-1500:])
    capture = json.loads(sealed.stdout.strip().splitlines()[-1])["root"]
    open(os.path.join(here, os.environ.get("RECORD", "base27.txt")), "w", encoding="utf-8").write(capture + "\n")
    print(capture)
finally:
    subprocess.run(["chmod", "-R", "u+w", work], capture_output=True)
    shutil.rmtree(work, ignore_errors=True)
