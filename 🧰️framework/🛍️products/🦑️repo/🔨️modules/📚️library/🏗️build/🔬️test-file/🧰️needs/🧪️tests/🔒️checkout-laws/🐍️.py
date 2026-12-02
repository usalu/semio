import json
import os
import re
import sys


def reads(text, rule):
    verbs = "|".join(re.escape(verb) for verb in rule["verbs"])
    return bool(re.search(rule["git"], text) and re.search("[\"'](?:" + verbs + ")[\"']", text) and not re.search(rule["creates"], text))


def walk(root, skip):
    for base, folders, names in os.walk(os.path.join(root, "🧰️framework")):
        folders[:] = [name for name in folders if name not in skip]
        if "/🧪️tests/" not in base + "/":
            continue
        for name in names:
            if name.endswith(".ts"):
                yield os.path.join(base, name)


def main():
    request = json.load(sys.stdin)
    rule = request["rule"]
    answer = {"cases": [reads(case["text"], rule) for case in request["cases"]]}
    if "root" in request:
        with open(request["schema"], encoding="utf8") as handle:
            patterns = json.load(handle)["definitions"]["Protocol"]["const"]["importPatterns"]
        with open(request["policy"], encoding="utf8") as handle:
            for runner in json.load(handle)["runners"]:
                patterns += runner["imports"]
        found = []
        for path in walk(request["root"], request["skip"]):
            with open(path, encoding="utf8", errors="replace") as handle:
                text = handle.read()
            if any(re.search(pattern, text) for pattern in patterns) and reads(text, rule):
                found.append(os.path.relpath(path, request["root"]))
        answer["files"] = sorted(found)
    json.dump(answer, sys.stdout, ensure_ascii=False)


main()
