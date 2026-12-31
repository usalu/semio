"""🛟️ Independent reading of the rule of the class `setup-folder`: from the origin, the entry and the mark of a case to its state and whether a real run makes the mark. Reads the case file, prints one row per case."""
import json,re,sys
def state(case):
    if case["origin"] is None or re.fullmatch(r"g[0-9]+-m[0-9]{2}",case["origin"]) is None:return "setup-no-origin"
    if case["entry"]=="none" or case["entry"].startswith("folder of "):return "setup-missing"
    if case["entry"]!="folder":return "setup-no-folder"
    return "setup-unprotected" if case["mark"]=="none" else "setup-was-protected"
print(json.dumps([[case["id"],state(case),state(case)=="setup-unprotected"] for case in json.load(open(sys.argv[1],encoding="utf8"))["cases"]]))
