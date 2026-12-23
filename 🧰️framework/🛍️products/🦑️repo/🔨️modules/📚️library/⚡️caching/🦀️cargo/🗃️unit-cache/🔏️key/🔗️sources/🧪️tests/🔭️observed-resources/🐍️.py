"""🐍 Independent reading of dependency files for the compiler resource root (stdlib only). usage: python -I this.py fixture.json schema.json"""
import json, sys


def find(node, name):
    if isinstance(node, dict):
        if isinstance(node.get(name), list):
            return node[name]
        node = list(node.values())
    if isinstance(node, list):
        for child in node:
            found = find(child, name)
            if found is not None:
                return found
    return None


fixture = json.load(open(sys.argv[1], encoding="utf8"))
names = set(find(json.load(open(sys.argv[2], encoding="utf8")), "observationEnvironmentNames"))
print(json.dumps([any(line.startswith("# env-dep:") and line[10:].split("=", 1)[0] in names for line in case["depInfo"].splitlines()) for case in fixture["cases"]]))
