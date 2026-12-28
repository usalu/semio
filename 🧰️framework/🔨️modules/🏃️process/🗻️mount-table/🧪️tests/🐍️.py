"""Independent answer for the mount table cases."""
import json
import posixpath
import re
import sys


def row_of(line, platform):
    device, on, rest = line.partition(" on ")
    body, opening, options = rest.rpartition(" (")
    if not on or not device or not opening or not options.endswith(")") or "(" in options or options[:-1].find(")") >= 0:
        return None
    if platform == "darwin":
        path, kind = body, options[:-1].split(",")[0]
    else:
        path, separator, kind = body.rpartition(" type ")
        if not separator or " " in kind:
            return None
    return {"device": device, "path": path, "type": kind.strip()} if path and kind else None


def volumes_of(text):
    blocks = re.split(r"(?m)^[ \t]*(\\\\\?\\Volume\{[0-9a-fA-F-]{36}\}\\)[ \t]*\r?$", text)
    if len(blocks) == 1:
        return "no-root"
    rows = []
    for device, body in zip(blocks[1::2], blocks[2::2]):
        entries = [line.strip() for line in body.split("\n") if line[:1] in (" ", "\t") and line.strip()]
        if not entries:
            return "cut-off"
        for entry in entries:
            if re.match(r"[A-Za-z]:\\", entry):
                rows.append({"device": device, "path": entry if len(entry) <= 3 else entry.rstrip("\\"), "type": "volume"})
    return rows


def key_of(path):
    return path.replace("\\", "/").rstrip("/").lower() if re.match(r"[A-Za-z]:", path) else path


def resolved_of(query):
    fails, links = query.get("fails", {}), query.get("links", {})
    at, rest = query["path"], []
    while True:
        code = fails.get(at)
        if code is None:
            found = links.get(at, query["real"] if at == query["path"] else at)
            return posixpath.join(found, *rest) if rest else found
        if code not in ("ENOENT", "ENOTDIR"):
            return None
        up = posixpath.dirname(at)
        if up == at:
            return query["path"]
        rest.insert(0, posixpath.basename(at))
        at = up


def table_of(run, platform):
    if platform not in ("darwin", "linux", "win32"):
        return {"kind": "unknown", "reason": "platform"}
    if run.get("error", {}).get("code") == "ETIMEDOUT" or run["signal"] is not None:
        return {"kind": "unknown", "reason": "timeout"}
    if "error" in run or run["status"] != 0:
        return {"kind": "unknown", "reason": "failed"}
    text = run["stdout"] or ""
    if not text:
        return {"kind": "unknown", "reason": "empty"}
    if platform == "win32":
        found = volumes_of(text)
        if isinstance(found, str):
            return {"kind": "unknown", "reason": found}
        if not any(re.fullmatch(r"[A-Za-z]:\\", row["path"]) for row in found):
            return {"kind": "unknown", "reason": "no-root"}
        return {"kind": "read", "rows": found}
    rows = [row_of(line, platform) for line in text[:-1].split("\n")]
    if not text.endswith("\n") or None in rows:
        return {"kind": "unknown", "reason": "cut-off"}
    if not any(row["path"] == "/" for row in rows):
        return {"kind": "unknown", "reason": "no-root"}
    return {"kind": "read", "rows": rows}


vectors = json.load(sys.stdin)
tables = [table_of(case["run"], case["platform"]) for case in vectors["cases"]]
answers = []
for query in vectors["queries"]:
    table = tables[query["case"]]
    if table["kind"] == "unknown":
        answers.append({"state": table, "below": None})
        continue
    resolved = resolved_of(query)
    if resolved is None:
        answers.append({"state": {"kind": "unknown", "reason": "unresolved"}, "below": None})
        continue
    names = {key_of(query["path"]), key_of(resolved)}
    paths = [row["path"] for row in table["rows"]]
    below = sorted((path for path in paths if any(key_of(path) != name and key_of(path).startswith(name.rstrip("/") + "/") for name in names)), key=len, reverse=True)
    answers.append({"state": {"kind": "mounted" if names & {key_of(path) for path in paths} else "not-mounted"}, "below": below})
print(json.dumps({"tables": tables, "answers": answers}))
