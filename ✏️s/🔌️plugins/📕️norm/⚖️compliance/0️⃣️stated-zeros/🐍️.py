"""0️⃣ Independent reference of the stated zeros. Entries are found through RFC 6901 pointers and the third-party `jsonpointer`, not through the path walk of the Rust and TypeScript twins."""

import re

import jsonpointer

ABSENT = object()
STEP = re.compile(r"\[id=(?P<id>[^\].=]+)\]|(?:^|\.)(?P<name>[^.\[\]]+)")


def steps(path):
    """🪜️ The steps of a path as `(kind, text)`, or `None` when a part of it is no field and no id selector."""
    found = list(STEP.finditer(path))
    return [(match.lastgroup, match[match.lastgroup]) for match in found] if path and "".join(match[0] for match in found) == path else None


def template(path):
    parts = steps(path)
    return None if parts is None else "".join("[]" if kind == "id" else ("." if index else "") + text for index, (kind, text) in enumerate(parts))


def entry(root, path):
    pointer = []
    for kind, text in steps(path) or [("name", "\0")]:
        held = jsonpointer.JsonPointer.from_parts(pointer).resolve(root, ABSENT)
        if kind == "id" and isinstance(held, list):
            rows = [index for index, row in enumerate(held) if isinstance(row, dict) and row.get("id") == text]
            if len(rows) != 1:
                return ABSENT
            text = rows[0]
        elif not isinstance(held, dict):
            return ABSENT
        pointer.append(text)
    return jsonpointer.JsonPointer.from_parts(pointer).resolve(root, ABSENT)


def number_is_zero(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and value == 0


def is_zero(value, member):
    return number_is_zero(value) if member is None else isinstance(value, list) and any(isinstance(row, dict) and number_is_zero(row.get(member)) for row in value)


def covering(paths, path):
    for rule in filter(lambda rule: rule["used"], paths):
        row = re.fullmatch(r"(.*)\[[0-9]+\]\.([^.\[\]]+)", path)
        named = path if rule["member"] is None else row[1] if row and row[2] == rule["member"] else None
        if named is not None and template(named) == rule["template"]:
            return named
    return None


def faults(statements, paths, root):
    rules, seen, found = {rule["template"]: rule for rule in paths}, set(), []
    for index, statement in enumerate(statements):
        path = statement["path"]
        rule = rules.get(template(path))
        value = entry(root, path)
        fault = "notAccepted" if rule is None else "repeated" if path in seen else None if not rule["used"] else "missing" if value is ABSENT else None if is_zero(value, rule["member"]) else "notZero"
        seen.add(path)
        if fault:
            found.append([index, fault])
    return found


def basis(statements, paths, path, root):
    named = covering(paths, path)
    held = [statement for statement in statements if statement["path"] == named]
    if len(held) != 1 or faults(held, paths, root):
        return {"basis": "open"}
    reason = held[0]["reason"].strip()
    return {"basis": "stated", "reason": reason} if reason else {"basis": "reasonMissing"}


def followed(statements, before, after):
    return [statement for statement in statements if entry(before, statement["path"]) == entry(after, statement["path"])]


def restated(statements, held, before, after, renamed):
    old, new = renamed or ("", "")
    moved = [(statement, new + statement["path"][len(old):] if statement["path"].startswith(old) else statement["path"]) for statement in statements]
    kept = {statement["path"] for statement in held}
    return [{"path": path, "reason": statement["reason"]} for statement, path in moved if entry(before, statement["path"]) is not ABSENT and entry(before, statement["path"]) == entry(after, path) and path not in kept]


def applied(rows, base):
    held = {statement["path"]: statement["reason"] for statement in base}
    for path in rows["withdrawn"]:
        held.pop(path, None)
    held.update((statement["path"], statement["reason"]) for statement in rows["stated"])
    return [{"path": path, "reason": held[path]} for path in sorted(held)]
