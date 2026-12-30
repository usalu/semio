"""🧯️ All faults of the current pass of the component checks, so that a pass is cut only when it has nothing more to teach and every repair is live: per job whether it ended, and per fault the file and line and whether the live file differs from the capture.
Usage: python3 pass-faults.py"""
import glob, json, os, re

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
jobs = os.path.join(here, "🗑️generated", "jobs")
repaired = waiting = open_jobs = 0
for definition in sorted(glob.glob(os.path.join(glob.escape(jobs), "stack-A*.job"))):
    name = definition[: -len(".job")]
    ended = os.path.exists(name + ".result")
    open_jobs += not ended
    if not os.path.exists(name + ".log"):
        continue
    text = open(name + ".log", encoding="utf8", errors="replace").read()
    tree = re.search(r"^\[one-local-cargo\] tree (.+)$", text, re.M)
    faults = list(dict.fromkeys(re.findall(r"^(error(?:\[E\d+\])?: .+)\n\s*--> (.+?):(\d+):\d+", text, re.M)))
    workspace = json.load(open(definition, encoding="utf8"))[1]
    print(f"{os.path.basename(name)}: {'ended' if ended else 'open'}, {len(faults)} fault(s)")
    for message, path, line in faults:
        plain = os.path.normpath(path.replace(tree[1] + "/", "") if tree else path)
        if not os.path.exists(os.path.join(root, plain)):
            plain = os.path.join(workspace, plain)
        live, held = os.path.join(root, plain), os.path.join(tree[1], plain) if tree else None
        changed = bool(held) and os.path.exists(live) and os.path.exists(held) and open(live, "rb").read() != open(held, "rb").read()
        repaired += changed
        waiting += not changed
        print(f"  {plain}:{line} | {message[:160]} | {'live file changed' if changed else 'live file as captured (a manifest or another file may repair it)'}")
cut = "nothing more to learn: cut when every repair is confirmed live" if not open_jobs else f"let it run: {open_jobs} job(s) still open"
print(f"faults with changed file {repaired}, unchanged {waiting}; {cut}")
