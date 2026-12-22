"""Independent oracle of the test Python: judges every vector of 🔣️.json from the probe text alone with its own parsing, and prints the versions the lock (`uv.lock`, read with a regular expression over its `[[package]]` tables) pins for the packages the protocol names."""
import json, re, sys

vectors = json.load(open(sys.argv[1], encoding="utf8"))
protocol = json.load(open(sys.argv[2], encoding="utf8"))
lock = open(sys.argv[3], encoding="utf8").read()

def verdict(row):
    names = [row["environment"].get("SEMIO_TEST_PYTHON_BINARY"), row["environment"].get("SEMIO_PYTHON"), row["provisioned"]]
    tried, last = [], None
    for path in dict.fromkeys(n for n in names if n and n.startswith("/")):
        tried.append(path)
        if path not in row["exists"]:
            last = "start"; continue
        run = row["runs"][path]
        if run["status"] != 0:
            last = "start"; continue
        out = run["stdout"] or {"python": "", "set": {}}
        seen = {"python": out["python"], **protocol["packages"], **out["set"]}
        if not seen.get("python", "").startswith("3."):
            last = "major"; continue
        bad = next((n for n, pin in protocol["packages"].items() if seen.get(n, "-") != pin), None)
        if bad is not None:
            last = "missing" if seen.get(bad, "-") == "-" else "differs"; continue
        return {"path": path, "tried": tried, "reason": None}
    return {"path": None, "tried": tried, "reason": last or "none"}

locked = {m.group(1): m.group(2) for m in re.finditer(r'^\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"', lock, re.M) if m.group(1) in protocol["packages"]}
print(json.dumps({"verdicts": [verdict(r) for r in vectors], "locked": locked}))
