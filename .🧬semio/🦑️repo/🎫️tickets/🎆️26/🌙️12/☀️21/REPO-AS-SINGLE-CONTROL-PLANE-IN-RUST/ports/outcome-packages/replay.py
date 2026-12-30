"""🎭️ Replays the waiting turns in place on one copy of the tree and keeps, per turn, the files it changed before and after.
Usage: python3.12 -I replay.py <copy> <layers folder> [--only turn,turn] [--live turn,turn]   (never the live tree; turns that are live already are skipped)"""
import json, os, pathlib, shutil, subprocess, sys

copy, layers = (pathlib.Path(word).resolve() for word in sys.argv[1:3])
if (copy / ".git").exists():
    sys.exit("this is a repository, not a copy")
spec = json.loads((copy / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/rehearsal/steps.json").read_text())
ticket = copy / spec["ticket"]
ports = ticket / "ports"
env = {**os.environ, "GIT_CEILING_DIRECTORIES": str(copy.parent), "SEMIO_REPO_SELF_REINSTALL": "off", "SEMIO_REPO_DOWNLOADS": "off", "CARGO_NET_OFFLINE": "true"}
only = set(sys.argv[sys.argv.index("--only") + 1].split(",")) if "--only" in sys.argv else None
live = set(sys.argv[sys.argv.index("--live") + 1].split(",")) if "--live" in sys.argv else set()
script = (ports / "snapshot-lane/turn5.sh").read_text().split("\n")
named = [f"../{path}.patch" for key in ("before=", "patches=") for line in script if line.startswith(key) for path in line.split('"')[1].split()]
steps, seen = [], False
for step in spec["steps"]:
    if step["turn"] == "5":
        if not seen:
            steps += [{"turn": "5", "owner": "a4e16", "patch": path} for path in named]
        seen = True
    else:
        steps.append(step)


def stamps():
    found = {}
    stack = [copy]
    while stack:
        with os.scandir(stack.pop()) as entries:
            for entry in entries:
                if entry.is_dir(follow_symlinks=False):
                    if entry.path != str(ticket):
                        stack.append(entry.path)
                elif entry.is_file(follow_symlinks=False):
                    facts = entry.stat(follow_symlinks=False)
                    found[os.path.relpath(entry.path, copy)] = (facts.st_mtime_ns, facts.st_size, facts.st_ino)
    return found


def run(words, extra=None):
    return subprocess.run(words, cwd=copy, capture_output=True, text=True, env={**env, **(extra or {})}, timeout=100)


def perform(step):
    if "patch" in step:
        files = [str(ports / name) for name in step["patch"].split()]
        done = run(["git", "apply", *files])
        if done.returncode and run(["git", "apply", "--check", "-R", *files]).returncode == 0:
            return "already in the tree", ""
    elif "bash" in step:
        done = run(["bash", str(ports / step["bash"])], {key: value.replace("{root}", str(copy)).replace("ports:", f"{ports}/") for key, value in step["env"].items()})
    elif "sh" in step:
        done = run(["sh", str(ports / step["sh"]), str(copy)])
    elif "tree" in step:
        words = step["tree"].split()
        done = run([sys.executable, "-I", str(copy / words[0]), *words[1:]])
    elif "delete" in step:
        for line in filter(None, map(str.strip, (ports / step["delete"]).read_text().split("\n"))):
            target = (copy / line).resolve()
            if copy not in target.parents:
                sys.exit("outside the copy: " + line)
            shutil.rmtree(target) if target.is_dir() else target.unlink(missing_ok=True)
        return "applied", ""
    else:
        words = [str(ports / word[6:]) if word.startswith("ports:") else word.replace("{root}", str(copy)) for word in step["run"].split()]
        done = run([sys.executable, "-B" if step.get("imports") else "-I", str(ports / words[0]), *words[1:]], step.get("env"))
    return ("applied", "") if done.returncode == 0 else ("FAILED", (done.stdout + done.stderr)[-1200:])


RECUT = {
    "windows-short-root/windows-short-root.patch": "windows-short-root/windows-short-root.turn15.patch",
    "cache-gc/adopted-booking.patch": "cache-gc/adopted-booking.turn15.patch",
}
for step in steps:
    if step.get("patch") in RECUT and (ports / RECUT[step["patch"]]).exists():
        step["patch"], step["turn"] = RECUT[step["patch"]], "15"
steps += [{"turn": "15", "patch": f"cache-gc/{name}.turn15.patch"} for name in ("native-removal-door", "warden-says-refused")]
original = layers / "base"
before = stamps()
if not original.exists():
    subprocess.run(["cp", "-cR", str(copy), str(original)], check=True) if "--whole-base" in sys.argv else original.mkdir(parents=True)
turns = list(dict.fromkeys(step["turn"] for step in steps))
for turn in turns:
    todo = [step for step in steps if step["turn"] == turn and not step.get("done")]
    if not todo or turn in live or (only and turn not in only):
        continue
    for step in todo:
        state, output = perform(step)
        name = next(step[key] for key in ("patch", "run", "bash", "sh", "tree", "delete") if key in step)
        print(f"{turn}\t{state}\t{name}{chr(10) + output if output else ''}", flush=True)
    after = stamps()
    rows = sorted(path for path in {*before, *after} if before.get(path) != after.get(path))
    for path in rows:
        if path in after:
            target = layers / f"turn-{turn}" / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(copy / path, target)
    (layers / f"turn-{turn}.json").write_text(json.dumps({"changed": [path for path in rows if path in after], "removed": [path for path in rows if path not in after]}, ensure_ascii=False, indent=1))
    print(f"{turn}\t{len(rows)} files", flush=True)
    before = after
