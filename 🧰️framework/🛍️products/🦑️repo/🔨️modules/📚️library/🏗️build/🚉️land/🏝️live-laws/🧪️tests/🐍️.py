import json
import sys


def live_laws(files, request):
    only = {name for name, rule in request["conditions"].items() if rule.get("checkoutOnly") is True}
    asked = {row["file"]: row.get("conditions", []) for row in request["files"]}
    found = []
    for file in files:
        if file not in found and any(name in only for name in asked.get(file, [])):
            found.append(file)
    return found


def main():
    request = json.load(sys.stdin)
    json.dump([live_laws(case["files"], request) for case in request["cases"]], sys.stdout, ensure_ascii=False)


main()
