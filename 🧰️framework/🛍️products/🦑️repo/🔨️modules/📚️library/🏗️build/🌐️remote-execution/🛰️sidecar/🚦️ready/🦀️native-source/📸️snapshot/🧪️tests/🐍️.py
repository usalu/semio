"""📸️ Independent model of the native snapshot and of the digest calls of the heal watcher: argv is the vectors and the native input schema; stdout the inputs and hashes after every step and the calls and action of every watcher row."""
import hashlib
import json
import posixpath
import re
import sys


def inputs(tree, policy):
    found = []
    for path in tree:
        parts = path.split("/")
        below = any(path.startswith(root + "/") for root in policy["roots"]) and not any(part in policy["skipDirectories"] for part in parts[:-1])
        if path in policy["files"] or below and (parts[-1] in policy["names"] or any(parts[-1].endswith(suffix) for suffix in policy["suffixes"])):
            found.append(path)
    targets = []
    for path in found:
        if path.endswith(".rs"):
            for match in re.finditer(r'include_(?:str|bytes)!\("([^"]+)"\)', tree[path]):
                targets.append(posixpath.normpath(posixpath.join(posixpath.dirname(path), match.group(1))))
    return sorted(set(found + targets), key=lambda path: path.encode("utf-8"))


def main():
    with open(sys.argv[1], encoding="utf-8") as file:
        vectors = json.load(file)
    with open(sys.argv[2], encoding="utf-8") as file:
        policy = json.load(file)["definitions"]["Policy"]["const"]
    tree, steps = dict(vectors["tree"]), []
    for step in vectors["steps"]:
        tree.update(step["write"])
        for path in step["delete"]:
            del tree[path]
        paths = inputs(tree, policy)
        hashes = {path: hashlib.sha256(tree[path].encode("utf-8")).hexdigest() for path in [*vectors["extra"], *paths] if path in tree}
        steps.append({"paths": paths, "hashes": hashes})
    looks = []
    for row in vectors["looks"]:
        heals = row["fleet"] and not row["compatible"]
        looks.append({"treeCalls": row["looks"] if heals and row["eligible"] else 0, "action": "none" if not heals else "settling" if row["eligible"] else "ineligible"})
    assert all("{done}" in policy["texts"]["scanning"]["hashing"][language] and policy["texts"]["scanning"]["listing"][language] for language in ("en", "de"))
    print(json.dumps({"steps": steps, "looks": looks}))


main()
