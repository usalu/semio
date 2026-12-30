"""🚧️ Applies the patch steps of `build-pause.ts` in order to private copies of the live files they touch and names every patch that no longer applies; needs no build lane and hardly any memory.

`/usr/bin/python3 -I -B collision-check.py [--watch[=seconds]] [--live=<root>] [--steps=<build-pause.ts>]`

Script steps are not run: a refused patch is reported as unjudged when it needs one other than the registry steps, when it touches a file one of them wrote in the last rehearsal (`🗑️generated/build-pause-written.json`), or follows an unjudged patch on a file. Exit 1 when a patch is refused; with `--watch` it returns once the refusals differ from the first pass.
"""
import json, pathlib, re, shutil, subprocess, sys, tempfile, time

OPTIONS = dict(a[2:].partition("=")[::2] for a in sys.argv[1:])
STEPS = pathlib.Path(OPTIONS.get("steps") or pathlib.Path(__file__).resolve().parent / "build-pause.ts")
TICKET = STEPS.parent
LIVE = pathlib.Path(OPTIONS.get("live") or next((p for p in TICKET.parents if (p / "🧰️framework").is_dir()), TICKET))
REGISTRY = re.compile(r"rows-|ndp-tables$|registry-tables$")


def steps():
    """🪜️ The listed steps in order: id and, for a patch step, its file, needs, directory and left-out patch."""
    text = STEPS.read_text(encoding="utf-8")
    constants = dict(re.findall(r'^const (\w+) = [`"]([^`"]*)[`"];', text, re.M))
    def resolve(value):
        return re.sub(r"\$\{(\w+)\}", lambda m: resolve(constants[m[1]]), value)
    body = text[text.index("const listed"):]
    for kind, name, line in re.findall(r'^  (\w+)\("([\w-]+)"(.*)$', body, re.M):
        file = re.match(r', "[^"]*", "([^"]+\.patch)"', line) if kind == "patch" else None
        needs = re.search(r"needs: \[([^\]]*)\]", line)
        directory = re.search(r"directory: (\w+)", line)
        exclude = re.search(r'exclude: "([^"]+)"', line)
        yield name, file and file[1], re.findall(r'"([^"]+)"', needs[1]) if needs else [], directory and resolve(constants[directory[1]]), exclude and exclude[1], "tolerant: true" in line


def git(args, cwd):
    return subprocess.run(["git", "-c", "core.quotePath=false", "apply", *args], cwd=cwd, capture_output=True, text=True)


def touched(patch, directory, cwd):
    listed = git(["--numstat", "-z", *([f"--directory={directory}"] if directory else []), str(patch)], cwd).stdout
    return [row.split("\t", 2)[2] for row in listed.split("\0") if row.count("\t") >= 2]


def check():
    """🔎️ One pass: the refused patches with their first error, and every live file and patch read."""
    refused, read, copied, scripts, listed = {}, {STEPS}, set(), set(), list(steps())
    record = TICKET / "🗑️generated" / "build-pause-written.json"
    written = json.loads(record.read_text(encoding="utf-8")) if record.exists() else {}
    unknown = set()
    with tempfile.TemporaryDirectory(prefix="collision-check-") as folder:
        tree = pathlib.Path(folder)
        for name, file, needs, directory, exclude, tolerant in listed:
            if not file:
                scripts.add(name)
                unknown.update(written.get(name, []))
                continue
            patch = TICKET / file
            read.add(patch)
            if not patch.exists():
                continue
            paths = touched(patch, directory, tree)
            for path in paths:
                read.add(LIVE / path)
                if path not in copied and (LIVE / path).is_file():
                    (tree / path).parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(LIVE / path, tree / path)
                copied.add(path)
            left = touched(TICKET / exclude, None, tree) if exclude and (TICKET / exclude).exists() else []
            options = [f"--exclude={path}" for path in left] + ([f"--directory={directory}"] if directory else [])
            ran = git([*options, str(patch)], tree)
            if ran.returncode and tolerant:
                options += [f"--exclude={path}" for path in set(re.findall(r"^error: patch failed: (.*):\d+$", ran.stderr, re.M))]
                ran = git([*options, str(patch)], tree)
            if ran.returncode and git(["--reverse", "--check", *options, str(patch)], tree).returncode:
                after = [need for need in needs if need in scripts and not REGISTRY.match(need)]
                behind = f"script step {', '.join(after)}" if after else "a script step or an unjudged patch on the same files" if unknown.intersection(paths) else ""
                if behind:
                    unknown.update(paths)
                refused[name] = (f"unjudged, after {behind}: " if behind else "") + next((line for line in ran.stderr.splitlines() if line.startswith("error:")), "refused")
    return refused, read


def stamp(paths):
    return {path: path.stat().st_mtime_ns if path.exists() else 0 for path in paths}


def report(refused):
    print("\n".join(f"REFUSED {name}: {why}" for name, why in refused.items()) or "every patch applies", flush=True)
    return 1 if any(not why.startswith("unjudged") for why in refused.values()) else 0


first, read = check()
code = report(first)
if "watch" in OPTIONS:
    seen = stamp(read)
    while True:
        time.sleep(float(OPTIONS["watch"] or 60))
        if stamp(read) == seen:
            continue
        refused, read = check()
        seen = stamp(read)
        if set(refused) != set(first):
            print(time.strftime("%H:%M:%S changed:"), flush=True)
            code = report(refused)
            break
sys.exit(code)
