"""Independent oracle of the closure digest of `remoteClosureOfEntriesV1` and `remoteClosureWithStartsV1`: for every case of the vectors prints the number of entries, the digest and the runs (first path, number of lines, sha256), and for a case with `other` or `extra` the runs of the same starts in which the second tree differs. Standard library only; the digest of an entry comes from the fixture files (sha256 of the content, `-` for an absent file); directory listings are no entries."""
import hashlib, json, math, sys

v = json.load(open(sys.argv[1], encoding="utf8"))
sha = lambda text: hashlib.sha256(text.encode("utf8")).hexdigest()
key = lambda text: text.encode("utf8")


def entries_of(files, listings, paths):
    return sorted(((path, sha(files[path]) if path in files else None) for path in paths), key=lambda r: key(r[0]))


def with_starts(rows, starts):
    lines = [[] for _ in starts]
    run = 0
    for path, digest in rows:
        while run + 1 < len(starts) and key(starts[run + 1]) <= key(path):
            run += 1
        lines[run].append(path + "\0" + (digest or "-") + "\n")
    groups = [{"from": s, "files": len(l), "sha256": sha("".join(l))} for s, l in zip(starts, lines)]
    total = sha("".join("%s\0%d\0%s\n" % (g["from"], g["files"], g["sha256"]) for g in groups))
    return {"files": len(rows), "digest": total, "groups": groups}


def closure(rows):
    size = max(1, math.ceil(len(rows) / v["maximumGroups"]))
    return with_starts(rows, [p for i, (p, _) in enumerate(rows) if i % size == 0])


def differences(want, have):
    out = []
    for at, (a, b) in enumerate(zip(want["groups"], have["groups"])):
        if a["sha256"] != b["sha256"] or a["files"] != b["files"]:
            shown = "".join(c if 0x20 <= ord(c) <= 0x7e else "\\u{%x}" % ord(c) for c in a["from"])
            out.append("run %d/%d from %s (requester %d files, here %d)" % (at + 1, len(want["groups"]), shown, a["files"], b["files"]))
    return out


def tree(case):
    if "generate" in case:
        g = case["generate"]
        files = {"t%d/s%d/Cargo.toml" % (i, j): "c%d-%d" % (i, j) for i in range(g["tops"]) for j in range(g["subs"])}
        return files, {}, list(files)
    return case["files"], case["listings"], case["entries"]


rows = []
for case in v["cases"]:
    files, listings, paths = tree(case)
    mine = closure(entries_of(files, listings, paths))
    row = {"name": case["name"], **mine}
    starts = [g["from"] for g in mine["groups"]]
    if "other" in case:
        o = case["other"]
        row["differences"] = differences(mine, with_starts(entries_of(o["files"], o["listings"], o["entries"]), starts))
    if "extra" in case:
        extra = dict(files)
        for p in case["extra"]:
            extra[p] = "extra"
        row["differences"] = differences(mine, with_starts(entries_of(extra, listings, paths + case["extra"]), starts))
    rows.append(row)
print(json.dumps(rows, sort_keys=True, ensure_ascii=False))
