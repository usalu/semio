import json
import sys


def held(path, overlay):
    parts = path.split("/")
    for base in overlay["roots"] + overlay["inputs"]:
        if parts[: len(base.split("/"))] == base.split("/"):
            return True
    return len(parts) == 1 and ("*" in overlay["rootFiles"] or path in overlay["rootFiles"])


def main():
    request = json.load(sys.stdin)
    json.dump([held(case["path"], case["overlay"]) for case in request["cases"]], sys.stdout)


main()
