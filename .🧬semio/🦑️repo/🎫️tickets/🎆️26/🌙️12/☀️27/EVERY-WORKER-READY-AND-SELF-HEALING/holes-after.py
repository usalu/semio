"""🕳️ Runs change-sets' stage-holes.py on every code package, one after the other, and keeps each answer as `holes.txt` in the package. For every hole it also says whether another package of any machine, or a held list, has the file. Reads live and the stages, writes only that file. Usage: holes-after.py [name part]"""
import collections, glob, json, os, re, subprocess, sys, time

STAGES = os.path.expanduser("~/.local/share/semio/")
LISTS = STAGES + "unsealed-2026-12-29/"
part = sys.argv[1] if len(sys.argv) > 1 else ""
folders = [f for f in sorted(glob.glob(STAGES + "m*-bring-*-stage")) if os.path.isfile(f + "/stage.json")]
where = collections.defaultdict(set)
for folder in folders:
    for path in json.load(open(folder + "/stage.json"))["bases"]:
        where[path].add(os.path.basename(folder)[:-6])
for listed in glob.glob(LISTS + "bring-m*/c.json"):
    machine = listed.split("/")[-2][6:]
    for row in json.load(open(listed)):
        where[row["path"]].add("held on " + machine)
print(time.strftime("%T"), len(folders), "packages,", len(where), "paths known", flush=True)
for folder in folders:
    name = os.path.basename(folder)[:-6]
    if part not in name or "tender" in name:
        continue
    done = subprocess.run(["nice", "python3", "-I", LISTS + "stage-holes.py", folder], capture_output=True, text=True, timeout=900)
    lines = [line for line in (done.stdout + done.stderr[-300:]).split("\n") if line.strip()]
    kept, elsewhere = [], collections.Counter()
    for line in lines:
        homes = set()
        for path in re.findall(r"[^\s'\"|]+/[^\s'\"|]+", line):
            homes |= {home for home in where.get(path, ()) if home != name}
        for home in homes:
            elsewhere[home] += 1
        kept.append(line + (" | HAS IT: " + ", ".join(sorted(homes)) if homes else ""))
    open(folder + "/holes.txt", "w").write("\n".join(kept) + "\n")
    print(time.strftime("%T"), name, "|", (lines or ["-"])[0][:150], "| found in", elsewhere.most_common(3), flush=True)
