"""👀️ Wakes flow-core: when another machine replaces one of its files, when the watched Cargo job reports its first error or its result, or after the deadline.

Usage: python3 flow-core-watch.py <job[:seen errors],...> <deadline epoch seconds>
"""
import pathlib, re, sys, time

ticket = pathlib.Path(__file__).resolve().parent
log = ticket / "🗑️generated" / "replaced.log"
jobs = ticket / "🗑️generated" / "jobs"
jobs_list, deadline = sys.argv[1], float(sys.argv[2])
started = time.time()
watched = [(entry.split(":")[0], int(entry.split(":")[1]) if ":" in entry else 0) for entry in jobs_list.split(",")]
modules = "🧰️framework/🛍️products/💻️os/🔨️modules/"
kept = [modules + "🌊️flow/", modules + "🧠️neural/", modules + "♾️infinite/🎲️board/", "🕸️NodeGraph/🧰️graph-core/", "🧪️tests/🔎️renderer-twins/"]
kept += [f"✏️s/🔌️plugins/🌊️flow/🧩️extensions/{name}/🧪️tests/" for name in ("📃️list", "🧠️logic", "📝️text", "📖️dictionary", "🏗️bim", "🧮️math")]
start = ticket / "🗑️generated" / "flow-core-watch.seen"
seen = int(start.read_text()) if start.exists() else len(log.read_text(encoding="utf-8", errors="replace").splitlines())
deferred = {
    ticket.parents[6] / modules / "🌊️flow/🌉️bridge/🦀️.rs": 'src.get("error")',
    ticket.parents[6] / modules / "📺️renderer/🧑‍🎨engine/🧪️tests/🔎️renderer-twins/🟦️.ts": "itemPortsFixture",
    ticket.parents[6] / modules / "🌊️flow/🖥️host/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs": "publish_held_baseline",
}
while time.time() < deadline:
    due = [str(path) for path, marker in deferred.items() if marker not in path.read_text(encoding="utf-8") and time.time() - path.stat().st_mtime >= 1200]
    if due:
        print("QUIET without our fix", *due, sep="\n")
        break
    lines = log.read_text(encoding="utf-8", errors="replace").splitlines()
    fresh = [line for line in lines[seen:] if any(part in line for part in kept) and "/🖍️drawing/" not in line and "/🌊️flow/🌉️bridge/" not in line and "🧪️tests/🔎️renderer-twins/" not in line and "evaluation-steps-and-tree-building/" not in line]
    seen = len(lines)
    start.write_text(str(seen))
    if fresh:
        print("REPLACED", *fresh, sep="\n")
        break
    woke = []
    fresh = [(path.stem, 0) for path in jobs.glob("165132-*.job") if path.stat().st_mtime > started or (path.with_suffix(".log").exists() and path.with_suffix(".log").stat().st_mtime > started)] if any(job == "*" for job, _ in watched) else []
    for job, known in [(job, known) for job, known in watched if job != "*"] + [entry for entry in fresh if entry[0] not in dict(watched)]:
        output = jobs / f"{job}.log"
        errors = len(re.findall(r"^error", output.read_text(encoding="utf-8", errors="replace"), re.M)) if output.exists() else 0
        if (jobs / f"{job}.result").exists() or errors > known:
            woke.append((job, errors))
    if woke:
        time.sleep(45)
        for job, errors in woke:
            print("JOB", job, "finished" if (jobs / f"{job}.result").exists() else "has errors", errors)
        break
    time.sleep(30)
else:
    print("DEADLINE")
print(time.strftime("%T"))
