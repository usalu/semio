"""🐍 Independent model of the owner digests of a sealed read.

Reads the fixture on stdin and prints, per case, the digest of every owner: the rows of an owner are the JSON texts `[kind,path,fact]`, sorted by UTF-16 code units and joined by a newline, hashed with SHA-256; the owner of a path is the project of its longest root directory (none: the workspace). Standard library only.
"""
import hashlib
import json
import sys

d = json.load(sys.stdin)
roots = {p["root"]: name for name, p in d["projects"].items()}


def owner_of(path):
    cut = path.rfind("/")
    while cut > 0:
        if path[:cut] in roots:
            return roots[path[:cut]]
        cut = path.rfind("/", 0, cut)
    return roots.get(".", "(workspace)")


def utf16(text):
    return text.encode("utf-16-be", "surrogatepass")


def digests(rows):
    groups = {}
    for row in rows:
        groups.setdefault(owner_of(row["path"]), []).append(json.dumps([row["kind"], row["path"], row["fact"]], separators=(",", ":"), ensure_ascii=False))
    return {o: hashlib.sha256("\n".join(sorted(groups[o], key=utf16)).encode("utf-8")).hexdigest() for o in sorted(groups, key=utf16)}


def take(case):
    name, rows = case["take"], d["rows"]
    if name == "all":
        return rows
    if name == "reversed":
        return list(reversed(rows))
    if name == "none":
        return []
    return [r for r in rows if r["path"] in case["only"]]


print(json.dumps([digests(take(c)) for c in d["cases"]], ensure_ascii=False))
