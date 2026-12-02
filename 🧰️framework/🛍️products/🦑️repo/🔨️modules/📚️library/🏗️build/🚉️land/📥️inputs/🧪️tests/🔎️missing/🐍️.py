import json
import re
import sys


def missing(case, overlay, root):
    held = set(case["overlay"])
    live = {root + "/" + path for path in case["live"]}
    found = set()
    for match in re.finditer(r"ENOENT[^'\"\n]*['\"]([^'\"\n]+)['\"]", case["output"]):
        path = match.group(1)
        if not path.startswith(overlay + "/"):
            continue
        relative = path[len(overlay) + 1:]
        segments = relative.split("/")
        if segments[0] == ".cache" or "node_modules" in segments:
            continue
        if path not in held and root + "/" + relative in live:
            found.add(relative)
    return sorted(found)


def main():
    request = json.load(sys.stdin)
    json.dump([missing(case, request["overlay"], request["root"]) for case in request["cases"]], sys.stdout, ensure_ascii=False)


main()
