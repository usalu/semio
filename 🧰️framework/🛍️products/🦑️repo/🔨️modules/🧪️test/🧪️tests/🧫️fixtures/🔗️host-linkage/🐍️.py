import json
import re
import sys

for vector in json.load(open(sys.argv[1], encoding="utf-8"))["vectors"]:
    names = {token for source in vector["sources"] for token in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", source)}
    print(json.dumps({"name": vector["name"], "linked": [package["name"] for package in vector["packages"] if package["library"] in names]}))
