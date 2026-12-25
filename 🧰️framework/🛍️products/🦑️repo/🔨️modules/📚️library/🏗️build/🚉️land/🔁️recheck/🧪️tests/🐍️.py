"""🧪️ Reads the recheck vectors with an independent matcher: which inputs cover a changed path, and which gates a change repeats."""
import json
import re
import sys
from pathlib import Path


def pattern(glob):
    parts = re.split(r"(\*\*/|\*\*|\*)", glob)
    return "".join({"**/": "(?:.*/)?", "**": ".*", "*": "[^/]*"}.get(part, re.escape(part)) for part in parts)


def covers(glob, path):
    return glob != "*" and re.fullmatch(pattern(glob), path) is not None


def main():
    vectors = json.loads((Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
    inputs = json.load(sys.stdin)
    stale = []
    for change in vectors["changes"]:
        hit = sorted(key for key, globs in inputs.items() if any(covers(glob, path) for glob in globs for path in change["paths"]))
        stale.append(sorted(set(hit) | ({"tests"} if any(key.startswith("test:") for key in hit) else set()) | ({"bench"} if hit else set())))
    print(json.dumps({"covers": [covers(row["input"], row["path"]) for row in vectors["matches"]], "stale": stale}))


main()
