"""👻️ After the deletion lists: runs change-sets' gone-names.py on every code package, one after the other, and keeps each answer as `gone-names.txt` in the package. Reads live and the stages, writes only that file. Norm, tender and the repo-library packages are left out (checked or read elsewhere). Usage: names-after.py [name part]"""
import collections, glob, json, os, subprocess, sys, time

STAGES = os.path.expanduser("~/.local/share/semio/")
TOOL = STAGES + "unsealed-2026-12-29/gone-names.py"
part = sys.argv[1] if len(sys.argv) > 1 else ""
for folder in sorted(glob.glob(STAGES + "m*-bring-*" + part + "*-stage")):
    name = os.path.basename(folder)
    if "repo-library" in name or name in ("m08-bring-norm-stage", "m08-bring-tender-stage") or not os.path.isfile(folder + "/stage.json"):
        continue
    bases = json.load(open(folder + "/stage.json"))["bases"]
    areas = [area for area, _ in collections.Counter("/".join(path.split("/")[:3]) for path in bases).most_common(3)]
    try:
        done = subprocess.run(["nice", "python3", "-I", TOOL, name, *areas], capture_output=True, text=True, timeout=240, cwd="/Users/ueli/Documents/semio")
        answer = done.stdout + done.stderr[-400:]
    except subprocess.TimeoutExpired:
        answer = "no answer within 240 s\n"
    open(folder + "/gone-names.txt", "w").write(answer)
    lines = answer.strip().split("\n")
    print(time.strftime("%T"), name, len(lines), "lines |", lines[0][:200], flush=True)
