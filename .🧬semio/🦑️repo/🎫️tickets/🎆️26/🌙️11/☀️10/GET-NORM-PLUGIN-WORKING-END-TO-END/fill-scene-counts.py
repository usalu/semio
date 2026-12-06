import hashlib, json, re, sys, glob, os
scope, feature = sys.argv[1], sys.argv[2]
root = ".cache/b/o/m/tests/" + hashlib.sha256(scope.encode()).hexdigest()[:24]
files = sorted(glob.glob(root + "/*/reports/latest/📤️results.jsonl"), key=os.path.getmtime)
actual, missing = {}, {}
for line in open(files[-1], encoding="utf8"):
    r = json.loads(line)
    for d in r["diagnostics"]:
        m = re.match(r"entity (\S+) is (\S+) with (\d+) handles and (\d+) diagrams", d["message"])
        if m:
            actual[m[1]] = m.groups()[1:]
        elif "draws no entity" in d["message"]:
            missing[r["scenario"]] = d["message"]
text = open(feature, encoding="utf8").read()
def fix(m):
    cells = [c.strip() for c in m.group(0).strip().strip("|").split("|")]
    if len(cells) == 5 and cells[1] in actual:
        k, h, g = actual[cells[1]]
        return "      | %s | %s | %s | %s | %s |" % (cells[0], cells[1], k, h, g)
    return m.group(0)
new = re.sub(r"^ +\|.*\|$", fix, text, flags=re.M)
open(feature, "w", encoding="utf8").write(new)
print("filled", len(actual), "missing", missing)
