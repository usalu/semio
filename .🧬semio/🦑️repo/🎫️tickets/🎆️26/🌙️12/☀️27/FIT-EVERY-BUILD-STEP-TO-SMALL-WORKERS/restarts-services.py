"""♻️ Says which running services of this machine have loaded files that a stage replaces, so its landing restarts them. Reads only. Usage: restarts-services.py <stage name>..."""
import glob, json, os, sys
R = os.path.expanduser("~/Documents/semio/"); H = os.path.expanduser("~/.local/share/semio/"); lists = {}
def paths(value):
    if isinstance(value, dict):
        for key, inner in value.items(): yield key; yield from paths(inner)
    elif isinstance(value, list):
        for inner in value: yield from paths(inner)
    elif isinstance(value, str): yield value
for name in sorted(glob.glob(R + ".cache/f/sidecars/*.runtime-closure.json")):
    lists[os.path.basename(name).split(".")[0]] = {p[len(R):] for p in paths(json.load(open(name, encoding="utf8"))) if p.startswith(R)}
print("lists:", {name: len(files) for name, files in lists.items()})
if not lists or min(map(len, lists.values())) == 0: sys.exit("NOTHING CHECKED: a list is missing or empty")
for stage in sys.argv[1:]:
    bases = set(json.load(open(H + stage + "/stage.json"))["bases"]); hit = {name: len(bases & files) for name, files in lists.items() if bases & files}
    print(stage, "| restarts", hit or "nothing")
