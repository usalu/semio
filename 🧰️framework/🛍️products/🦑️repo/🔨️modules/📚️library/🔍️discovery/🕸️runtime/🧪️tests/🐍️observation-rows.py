"""🐍 Independent judge of one receipt's compiler resource rows against the disk (standard library only). usage: python -I this.py receipt.json"""
import hashlib, json, os, sys

receipt = json.load(open(sys.argv[1], encoding="utf8"))


def sha(path):
    with open(path, "rb") as file:
        return hashlib.sha256(file.read()).hexdigest()


def listing(path):
    rows = sorted(os.scandir(path), key=lambda entry: entry.name.encode("utf8"))
    return [[entry.name, "symlink" if entry.is_symlink() else "directory" if entry.is_dir() else "file", os.readlink(entry.path) if entry.is_symlink() else None] for entry in rows]


def judge(row):
    units = {unit["name"]: unit for unit in receipt["units"]}
    producer, caller = units.get(row["producer"]), units.get(row["caller"])
    if producer is None or caller is None or caller["inputs"].get(row["capture"]) != row["captureSha256"] or sha(row["capture"]) != row["captureSha256"]:
        return False
    for read in row["resources"]:
        if read["operation"] not in producer["inputs"]:
            return False
        if read["kind"] == "read":
            if read["path"] not in caller["inputs"] or sha(read["path"]) != read["sha256"]:
                return False
        elif listing(read["path"]) != read["entries"]:
            return False
    return True


print(json.dumps(all(judge(row) for row in receipt["rows"])))
