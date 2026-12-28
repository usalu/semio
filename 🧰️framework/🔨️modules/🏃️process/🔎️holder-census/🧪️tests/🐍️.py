"""Independent answer for the holder census cases."""
import json
import posixpath
import re
import sys

HEAD = "lsof: WARNING: can't stat() "


def name_of(text):
    return re.sub(rb"\\x([0-9a-fA-F]{2})", lambda found: bytes([int(found[1], 16)]), text.encode()).decode()


def warnings_kept(stderr, paths, unresolved):
    blocks = [block for block in re.split(r"\n(?=\S)", stderr.strip("\n")) if block]
    if any(path in unresolved for path in paths):
        return "\n".join(blocks)
    kept = []
    for block in blocks:
        first = block.split("\n", 1)[0]
        if first.startswith(HEAD) and " file system " in first:
            mount = name_of(first.split(" file system ", 1)[1])
            if all(posixpath.commonpath([mount, path]) != mount for path in paths):
                continue
        kept.append(block)
    return "\n".join(kept)


def unknown(reason, detail=""):
    return {"kind": "unknown", "reason": reason, "detail": detail}


def answer(case):
    run, paths = case["run"], case["question"]["paths"]
    if run.get("missing"):
        return unknown("no-program")
    if run.get("timedOut"):
        return unknown("timeout")
    if run["status"] not in (0, 1):
        return unknown("failed", run["stderr"].strip())
    holders, pid = {}, None
    for line in run["stdout"].split("\n"):
        if re.fullmatch(r"p[0-9]+", line):
            pid = int(line[1:])
            holders.setdefault(pid, "")
        elif line.startswith("c") and pid is not None:
            holders[pid] = line[1:]
    rows = [{"pid": p, "command": c} for p, c in sorted(holders.items()) if c not in case.get("ignore", [])]
    if rows:
        return {"kind": "held", "holders": rows}
    unresolved = case.get("unresolved", [])
    kept = warnings_kept(run["stderr"], paths, unresolved)
    if kept:
        return unknown("unreadable", kept)
    if any(path in unresolved for path in paths):
        return unknown("unreadable", " ".join(paths))
    return {"kind": "free"}


def asked(row):
    question, present = row["question"], set(row["exists"])
    if question["of"] != "paths":
        return question
    kept = [path for path in question["paths"] if path in present]
    if kept:
        return {"of": "paths", "paths": kept}
    above = posixpath.dirname(question["paths"][0])
    while above not in present and posixpath.dirname(above) != above:
        above = posixpath.dirname(above)
    return {"of": "paths", "paths": [above]}


def listing(row):
    run = row["run"]
    listed = run["status"] in (0, 1) and (run["stdout"] != "" or row["listing"] not in ("open", "descriptors", "working-directories"))
    return {"listed": listed, "covers": listed and warnings_kept(run["stderr"], row["paths"], []) == ""}


def proc(row):
    paths = []
    for name, process in row["processes"].items():
        if "error" in process:
            if process["error"] != "ENOENT" and process["owner"] == row["uid"]:
                return None
            continue
        pid = int(name)
        paths.append([pid, "cwd", process["cwd"]])
        paths += [[pid, "fd", path] for path in process["descriptors"]]
        paths += [[pid, "map", line[line.index("/"):]] for line in process["maps"].split("\n") if "/" in line]
    return paths


given = json.load(sys.stdin)
print(json.dumps({"answers": [answer(case) for case in given["cases"]], "asked": [asked(row) for row in given["asked"]], "listings": [listing(row) for row in given["listings"]], "proc": [proc(row) for row in given["proc"]], "names": [name_of(row["escaped"]) for row in given["names"]]}))
