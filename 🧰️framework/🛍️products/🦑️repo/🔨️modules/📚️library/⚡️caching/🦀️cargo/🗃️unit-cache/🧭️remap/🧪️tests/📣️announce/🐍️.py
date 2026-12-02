import json,sys

def linked(case):
    canonical,cargo=case["canonical"],case["cargo"]
    if canonical=="" or cargo=="" or canonical==cargo: return []
    return sorted(name.replace(canonical,cargo) for name in case["files"] if canonical in name and not name.endswith(".tmp"))

print(json.dumps([sorted(linked(case)) for case in json.load(open(sys.argv[1]))["cases"]]))
