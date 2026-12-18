import json
import sys


def packets(raw):
    out, at = [], 0
    while at + 4 <= len(raw):
        head = raw[at:at + 4]
        if any(c not in b"0123456789abcdef" for c in head):
            return None
        size = int(head, 16)
        if size == 0:
            return out if at + 4 == len(raw) else None
        if size < 4 or at + size > len(raw):
            return None
        out.append(raw[at + 4:at + size])
        at += size
    return None


def decode(raw):
    parts = packets(raw)
    if not parts:
        return None
    text = b"".join(parts).decode("utf-8")
    if not text.endswith("\0"):
        return None
    fields = text[:-1].split("\0")
    if fields[0] == "" or any("\n" in field for field in fields):
        return None
    paths = fields[1:]
    return {"token": fields[0], **({"everything": True} if paths == ["/"] else {"paths": paths})}


def expand(doc, case):
    roots, excluded = set(doc["closure"]["roots"]), set(doc["closure"]["excluded"])
    live, known, empty = set(case["live"]), set(case["known"]), set(case.get("emptyDirectories", []))

    def belongs(path):
        parts = path.split("/")
        return not set(parts) & excluded and (len(parts) == 1 or parts[0] in roots)

    def clean(path):
        return path != "" and not path.startswith("/") and all(p not in ("", ".", "..") for p in path.split("/"))

    def is_dir(path):
        return path in empty or any(f.startswith(path + "/") for f in live)

    def tree(path):
        return {f for f in live if f.startswith(path + "/") and belongs(f) and all(belongs("/".join(f.split("/")[:n])) for n in range(1, len(f.split("/")) + 1))}

    def direct(path):
        return {f for f in live if f.startswith(path + "/") and "/" not in f[len(path) + 1:] and belongs(f)}

    found = set()
    for event in case["events"]:
        directory = event.endswith("/")
        path = event[:-1] if directory else event
        if not clean(path) or not belongs(path):
            continue
        if not directory:
            found.add(path)
        elif not is_dir(path):
            found.add(path)
            found |= {k for k in known if k.startswith(path + "/")}
        else:
            files = direct(path)
            found |= files
            below = any(k.startswith(path + "/") for k in known)
            members = files or any(f.startswith(path + "/") and belongs(f) for f in live)
            if members and not (files & known) and not below:
                found |= tree(path)
    return sorted(found)


decode_doc, expand_doc = (json.load(open(name, encoding="utf-8")) for name in sys.argv[1:3])
print(json.dumps({
    "decode": {row["id"]: decode(bytes.fromhex(row["hex"])) for row in decode_doc["cases"]},
    "expand": {row["id"]: expand(expand_doc, row) for row in expand_doc["cases"]},
}, ensure_ascii=False))
