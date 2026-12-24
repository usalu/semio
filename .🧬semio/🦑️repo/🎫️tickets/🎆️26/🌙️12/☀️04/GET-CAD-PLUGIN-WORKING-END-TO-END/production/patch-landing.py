#!/usr/bin/env python3
# 🧭 Checks which hunks of unified git patches are present in the live tree (stdlib only).
import re
import sys
from pathlib import Path

ROOT = Path("/Users/ueli/Documents/semio")
HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")


def unquote(path):
    if not (path.startswith('"') and path.endswith('"')):
        return path
    body, out, i = path[1:-1], bytearray(), 0
    esc = {"n": 10, "t": 9, '"': 34, "\\": 92}
    while i < len(body):
        c = body[i]
        if c == "\\" and i + 1 < len(body):
            if body[i + 1] in "01234567":
                out.append(int(body[i + 1:i + 4], 8))
                i += 4
                continue
            out.append(esc.get(body[i + 1], ord(body[i + 1])))
            i += 2
            continue
        out += c.encode("utf-8")
        i += 1
    return out.decode("utf-8")


def strip_side(path):
    path = unquote(path.split("\t")[0])
    return path[2:] if path[:2] in ("a/", "b/") else path


def parse(text):
    files, cur, lines, i = [], None, text.split("\n"), 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("--- "):
            old = strip_side(line[4:])
            new_line = lines[i + 1]
            new = strip_side(new_line[4:])
            cur = {"old": old, "new": new, "new_file": old == "/dev/null",
                   "deleted": new == "/dev/null", "hunks": []}
            files.append(cur)
            i += 2
            continue
        m = HUNK.match(line)
        if m and cur is not None:
            old_n = int(m.group(2)) if m.group(2) is not None else 1
            new_n = int(m.group(4)) if m.group(4) is not None else 1
            pre, post, added, removed = [], [], [], []
            i += 1
            while (old_n > 0 or new_n > 0) and i < len(lines):
                body = lines[i]
                tag, txt = (body[:1], body[1:]) if body else (" ", "")
                if tag == "\\":
                    i += 1
                    continue
                if tag in (" ", "") and (old_n > 0 or new_n > 0):
                    pre.append(txt); post.append(txt); old_n -= 1; new_n -= 1
                elif tag == "-":
                    pre.append(txt); removed.append(txt); old_n -= 1
                elif tag == "+":
                    post.append(txt); added.append(txt); new_n -= 1
                i += 1
            cur["hunks"].append({"pre": pre, "post": post, "added": added, "removed": removed})
            continue
        i += 1
    return files


def contains(seq, block):
    if not block:
        return True
    n = len(block)
    return any(seq[k:k + n] == block for k in range(len(seq) - n + 1))


def read_live(rel):
    p = ROOT / rel
    if not p.is_file():
        return None
    return [l.rstrip() for l in p.read_text(encoding="utf-8", errors="replace").split("\n")]


def hunk_state(hunk, live):
    if live is None:
        return "FILE-ABSENT"
    post = [l.rstrip() for l in hunk["post"]]
    pre = [l.rstrip() for l in hunk["pre"]]
    if contains(live, post):
        return "LANDED"
    lines = set(live)
    if all(a.rstrip() in lines for a in hunk["added"] if a.strip()):
        return "LINES-PRESENT-CONTEXT-CHANGED"
    if contains(live, pre):
        return "BASE-INTACT"
    return "CHANGED-OR-MOVED"


def audit(patch_path):
    text = Path(patch_path).read_text(encoding="utf-8")
    report = []
    for f in parse(text):
        rel = f["new"] if not f["deleted"] else f["old"]
        live = read_live(rel)
        added_total = present = removed_total = removed_left = 0
        live_set = set(live) if live else set()
        for h in f["hunks"]:
            for a in h["added"]:
                if a.strip():
                    added_total += 1
                    present += a.rstrip() in live_set
            for r in h["removed"]:
                if r.strip():
                    removed_total += 1
                    removed_left += r.rstrip() in live_set
        states = [hunk_state(h, live) for h in f["hunks"]]
        entry = {"path": rel, "new_file": f["new_file"], "deleted": f["deleted"],
                 "file_exists": live is not None, "added": added_total,
                 "added_present": present, "added_missing": added_total - present,
                 "removed": removed_total, "removed_still_present": removed_left,
                 "hunks": []}
        if f["new_file"]:
            new_body = [l.rstrip() for h in f["hunks"] for l in h["post"]]
            entry["new_file_matches"] = live is not None and live == new_body or (
                live is not None and contains(live, new_body))
        for idx, (h, s) in enumerate(zip(f["hunks"], states)):
            entry["hunks"].append({"index": idx + 1, "state": s,
                                   "first_added": next((a.strip() for a in h["added"] if a.strip()), "")[:110]})
        report.append(entry)
    return report


def main(paths):
    for p in paths:
        report = audit(p)
        tot = {"files": 0, "added": 0, "present": 0, "missing": 0, "removed": 0, "removed_left": 0}
        print(f"== {Path(p).name}")
        for e in report:
            tot["files"] += 1
            tot["added"] += e["added"]
            tot["present"] += e["added_present"]
            tot["missing"] += e["added_missing"]
            tot["removed"] += e["removed"]
            tot["removed_left"] += e["removed_still_present"]
            counts = {}
            for h in e["hunks"]:
                counts[h["state"]] = counts.get(h["state"], 0) + 1
            ntxt = " NEW-FILE(matches=%s)" % e.get("new_file_matches") if e["new_file"] else ""
            print(f"  {e['path']}\n    added={e['added']} present={e['added_present']} "
                  f"missing={e['added_missing']} removed={e['removed']} removed_still_present={e['removed_still_present']} "
                  f"exists={e['file_exists']}{ntxt} hunks={counts}")
            for h in e["hunks"]:
                if h["state"] != "LANDED":
                    print(f"      hunk {h['index']}: {h['state']}: {h['first_added']}")
        print(f"  TOTAL files={tot['files']} added={tot['added']} present={tot['present']} missing={tot['missing']} "
              f"removed={tot['removed']} removed_still_present={tot['removed_left']}")


if __name__ == "__main__":
    main(sys.argv[1:])
