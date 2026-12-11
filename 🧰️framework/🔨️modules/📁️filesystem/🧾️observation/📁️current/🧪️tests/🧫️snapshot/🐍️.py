import hashlib,json,sys

data=json.load(open(sys.argv[1]))
print(json.dumps({"cases":[{"original":hashlib.sha256(case["original"].encode()).hexdigest(),"rewritten":hashlib.sha256(case["rewritten"].encode()).hexdigest()} for case in data["cases"]],"rosters":[{"benign":all(row["after"].get(name)==kind for name,kind in row["initial"].items())} for row in data["rosters"]]}))
