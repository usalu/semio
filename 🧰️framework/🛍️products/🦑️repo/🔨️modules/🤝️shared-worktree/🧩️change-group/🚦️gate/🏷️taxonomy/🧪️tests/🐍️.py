"""🔮️ Second reading of the taxonomy vectors: folders that share an emoji with a neighbour in the owner table, and new folders the table does not list, by the standard library alone."""
import json
import re
import sys

CASES = json.load(open(sys.argv[1], encoding="utf-8"))
TAXONOMY = sys.argv[2]


def emoji(name):
    return name[: name.index("\ufe0f")]


def clashes(taxonomy):
    found = []
    for domains in taxonomy["mutationDomainOwners"].values():
        for names, prefix in [(list(domains), "")] + [(list(operations), domain + "/") for domain, operations in domains.items()]:
            for at, name in enumerate(names):
                twin = next((other for other in names[:at] if emoji(other) == emoji(name)), None)
                if twin:
                    found.append({"kind": "emoji", "folder": prefix + name, "neighbour": twin})
    return found


def judge(case):
    after = case["after"]
    if isinstance(after, str):
        return [], [], True
    before = case["before"] if TAXONOMY in case["members"] else after
    now, was = clashes(after), clashes(before)
    red, elsewhere = [c for c in now if c not in was], [c for c in now if c in was]
    seen = set()
    for root, domains in after["mutationDomainOwners"].items():
        for member in case["members"]:
            if not member.startswith(root + "/"):
                continue
            parts = member[len(root) + 1 :].split("/")
            if len(parts) < 3:
                continue
            domain, name = parts[0], parts[1]
            folder = root + "/" + domain + "/" + name
            if folder in seen or not re.match(after["mutationDirectoryPattern"], name) or name in domains.get(domain, {}):
                continue
            seen.add(folder)
            if any(path.startswith(folder + "/") for path in case["existing"]):
                continue
            red.append({"kind": "unlisted", "folder": domain + "/" + name})
            twin = next((other for other in domains.get(domain, {}) if emoji(other) == emoji(name)), None)
            if twin:
                red.append({"kind": "emoji", "folder": domain + "/" + name, "neighbour": twin})
    return red, elsewhere, False


failures = [case["id"] for case in CASES if judge(case) != (case["red"], case["elsewhere"], case["unread"])]
json.dump({"cases": len(CASES), "failures": failures}, sys.stdout, ensure_ascii=False)

