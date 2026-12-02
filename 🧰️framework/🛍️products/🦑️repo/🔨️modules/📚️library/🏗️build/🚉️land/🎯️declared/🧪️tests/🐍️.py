import json
import re
import sys


def is_test(case, patterns):
    path = case["path"]
    if "/🧪️tests/" not in path or not path.endswith(".ts") or path in case["helpers"]:
        return False
    return any(re.search(pattern, case["text"]) for pattern in patterns)


def main():
    request = json.load(sys.stdin)
    with open(request["schema"], encoding="utf8") as handle:
        patterns = json.load(handle)["definitions"]["Protocol"]["const"]["importPatterns"]
    with open(request["policy"], encoding="utf8") as handle:
        for runner in json.load(handle)["runners"]:
            patterns += runner["imports"]
    json.dump([is_test(case, patterns) for case in request["cases"]], sys.stdout)


main()
