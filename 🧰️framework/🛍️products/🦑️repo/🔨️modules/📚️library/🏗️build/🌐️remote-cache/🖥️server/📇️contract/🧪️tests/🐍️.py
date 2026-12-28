"""🐍️ Independent model of the outdated output contract. Reads {"cases":[{current, digest or null}]} from stdin and the policy from the schema given as argument, writes the outdated version or null per case."""
import hashlib
import json
import sys

policy = json.load(open(sys.argv[1], encoding="utf8"))["policy"]
out = []
for case in json.load(sys.stdin)["cases"]:
    known = {hashlib.sha256(f'"{number}"'.encode()).hexdigest()[: policy["digestCharacters"]]: number for number in range(1, case["current"] + 1)}
    version = known.get(case["digest"])
    out.append(version if version is not None and case["current"] - version > policy["maximumBehind"] else None)
json.dump(out, sys.stdout)
