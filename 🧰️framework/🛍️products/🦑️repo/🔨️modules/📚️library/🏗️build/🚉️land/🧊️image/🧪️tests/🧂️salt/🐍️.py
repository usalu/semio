"""🧂️ Independent reading of the transpile-cache salt of a root and of what a real run left in the cache. @see ../../🟦️.ts landImageSaltV1"""
import hashlib
import json
import os
import sys


def salt(root: str, prefix: str, length: int) -> str:
    return "\n" + prefix + hashlib.sha256(root.rstrip("/").encode("utf-8")).hexdigest()[:length] + "\n"


def lines(path: str) -> list[dict]:
    table = json.load(open(path, encoding="utf-8"))
    return [{"name": row["name"], "line": salt(row["root"], table["prefix"], table["digestLength"])} for row in table["cases"]]


def piles(directory: str, roots: list[str]) -> dict:
    rows = {}
    for name in sorted(os.listdir(directory)):
        if not name.endswith(".pile"):
            continue
        data = open(os.path.join(directory, name), "rb").read()
        rows[name] = [root for root in roots if root.encode("utf-8") in data]
    return rows


if __name__ == "__main__":
    mode = sys.argv[1]
    if mode == "lines":
        json.dump(lines(sys.argv[2]), sys.stdout, ensure_ascii=False)
    else:
        json.dump(piles(sys.argv[2], sys.argv[3:]), sys.stdout, ensure_ascii=False)
