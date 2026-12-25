"""🔮️ A second implementation of the `s.nest.nest3d` editing algebra and a third-party SQLite reader (CPython's sqlite3).

`python3 🐍️.py mutations <fixtures.json>` recomputes every case from its base and compares with the committed `after`.
`python3 🐍️.py vectors <mutations folder>` recomputes `after`, sparse delta and outcome of every committed vector and undoes each with its own inverse.
`python3 🐍️.py sqlite` reads database bytes from stdin and prints the stored rows as JSON.
"""
import copy
import json
import os
import pathlib
import sqlite3
import sys
import tempfile


def order(document):
    document["parts"].sort(key=lambda row: row["id"])
    document["containers"].sort(key=lambda row: row["id"])
    document["placements"].sort(key=lambda row: (row["partId"], row["copy"]))
    return document


def quantity(rows, identity):
    return next((row["quantity"] for row in rows if row["id"] == identity), 0)


def fits(document, placement):
    return placement["copy"] < quantity(document["parts"], placement["partId"]) and placement["containerCopy"] < quantity(document["containers"], placement["containerId"])


def key(row):
    return (row["partId"], row["copy"])


def apply(base, mutation):
    document = copy.deepcopy(base)
    kind = mutation["mutation"]
    verb = next(v for v in ("create", "delete", "change", "move", "set", "pin", "unpin", "unplace", "replace") if kind.startswith(v))
    noun = kind[len(verb):]
    if verb in ("create", "delete", "change") and noun != "Rules":
        table = "parts" if noun == "Part" else "containers"
        row = mutation.get(noun.lower())
        identity = row["id"] if row else mutation["id"]
        exists = any(item["id"] == identity for item in document[table])
        if exists == (verb == "create"):
            return document
        document[table] = [item for item in document[table] if item["id"] != identity] + ([] if verb == "delete" else [row])
        document["placements"] = [item for item in document["placements"] if fits(document, item)]
    elif kind == "changeRules":
        document["rules"] = mutation["rules"]
    elif verb in ("move", "set"):
        rows = [row for row in mutation["placements"] if fits(document, row)]
        kept = [] if verb == "set" else [row for row in document["placements"] if key(row) not in {key(new) for new in rows}]
        document["placements"] = kept + rows
    elif verb in ("pin", "unpin", "unplace"):
        keys = {key(row) for row in mutation["keys"]}
        if verb == "unplace":
            document["placements"] = [row for row in document["placements"] if key(row) not in keys]
        else:
            for row in document["placements"]:
                if key(row) in keys:
                    row["pinned"] = verb == "pin"
    else:
        document = copy.deepcopy(mutation["content"])
    return order(document)


def row_id(row):
    return row["id"] if "id" in row else f"{row['partId']}#{row['copy']}"


def rows_delta(before, after):
    old = {row_id(row): row for row in before}
    new = {row_id(row) for row in after}
    return {
        "removed": [{"id": row_id(row), "index": index} for index, row in enumerate(before) if row_id(row) not in new],
        "inserted": [{"index": index, "row": row} for index, row in enumerate(after) if row_id(row) not in old],
        "moved": [],
        "modified": sorted(({"id": row_id(row), "patch": {"row": row}} for row in after if row_id(row) in old and old[row_id(row)] != row), key=lambda entry: entry["id"]),
    }


def delta(before, after):
    lists = {name: rows_delta(before[name], after[name]) for name in ("parts", "containers", "placements")}
    return {"rules": after["rules"] if before["rules"] != after["rules"] else None, **lists}


def refused(level, code):
    return {"status": "rejected", "messages": [{"level": level, "code": code}]}


def outcome(before, mutation, after):
    kind = mutation["mutation"]
    table = "parts" if kind.endswith("Part") else "containers"
    identity = mutation.get("id") or (mutation.get("part") or mutation.get("container") or {}).get("id")
    exists = any(row["id"] == identity for row in before[table])
    if kind.startswith("create") and exists:
        return refused("fatal", "mutation.duplicate-id")
    if kind.startswith(("delete", "change")) and kind != "changeRules" and not exists:
        return refused("error", "mutation.target-missing")
    skipped = kind in ("movePlacements", "setPlacements") and not all(fits(before, row) for row in mutation["placements"])
    if before == after:
        return refused("error", "mutation.target-missing") if skipped else refused("warning", "mutation.no-op")
    return {"status": "applied", "messages": [{"level": "warning", "code": "mutation.partial"}]} if skipped else {"status": "applied"}


def inverse(before, mutation):
    """↩️ The operations that undo `mutation`, in the order they are recorded; apply them from last to first."""
    kind = mutation["mutation"]
    restore = lambda rows: [{"mutation": "movePlacements", "placements": rows}] if rows else []
    if kind in ("createPart", "createContainer"):
        noun = kind[len("create"):]
        identity = mutation[noun.lower()]["id"]
        exists = any(row["id"] == identity for row in before[noun.lower() + "s"])
        return [] if exists else [{"mutation": "delete" + noun, "id": identity}]
    if kind in ("deletePart", "deleteContainer", "changePart", "changeContainer"):
        verb, noun = ("delete", kind[6:]) if kind.startswith("delete") else ("change", kind[6:])
        table, reference = noun.lower() + "s", noun.lower() + "Id"
        identity = mutation["id"] if verb == "delete" else mutation[noun.lower()]["id"]
        old = next((row for row in before[table] if row["id"] == identity), None)
        if old is None:
            return []
        number = "copy" if noun == "Part" else "containerCopy"
        lost = [row for row in before["placements"] if row[reference] == identity and (verb == "delete" or row[number] >= mutation[noun.lower()]["quantity"])]
        return restore(lost) + [{"mutation": ("create" if verb == "delete" else "change") + noun, noun.lower(): old}]
    if kind == "changeRules":
        return [{"mutation": kind, "rules": before["rules"]}]
    if kind == "setPlacements":
        return [{"mutation": kind, "placements": before["placements"]}]
    if kind == "replaceContent":
        return [{"mutation": kind, "content": before}]
    old = {key(row): row for row in before["placements"]}
    if kind == "movePlacements":
        rows = [row for row in mutation["placements"] if fits(before, row)]
        added = [{"partId": row["partId"], "copy": row["copy"]} for row in rows if key(row) not in old]
        return restore([old[key(row)] for row in rows if key(row) in old]) + ([{"mutation": "unplacePlacements", "keys": added}] if added else [])
    named = [old[key(wanted)] for wanted in sorted(mutation["keys"], key=key) if key(wanted) in old]
    if kind == "unplacePlacements":
        return restore(named)
    pinned = kind == "pinPlacements"
    changed = [{"partId": row["partId"], "copy": row["copy"]} for row in named if row["pinned"] != pinned]
    return [{"mutation": "unpinPlacements" if pinned else "pinPlacements", "keys": changed}] if changed else []


def vectors(folder):
    checked, failed = 0, []
    for scenario in sorted(pathlib.Path(folder).glob("*/*")):
        read = lambda *path: json.loads((scenario.joinpath(*path) / "🔣️.json").read_text("utf-8"))
        before, after = read("📸️snapshot", "⬅️before"), read("📸️snapshot", "➡️after")
        mutation = read("🦠️mutation")
        computed = apply(before, mutation)
        undone = computed
        if read("🎯️outcome")["status"] == "applied":
            for step in reversed(inverse(before, mutation)):
                undone = apply(undone, step)
        ok = computed == after and delta(before, computed) == read("🔺️diff") and outcome(before, mutation, computed) == read("🎯️outcome") and (undone == before or read("🎯️outcome")["status"] == "rejected")
        checked += 1
        failed += [] if ok else [scenario.name]
    print(json.dumps({"checked": checked, "failed": failed}, ensure_ascii=False))


def mutations(path):
    with open(path, encoding="utf-8") as handle:
        fixtures = json.load(handle)
    failed = [case["name"] for case in fixtures["cases"] if apply(fixtures["base"], case["mutation"]) != case["after"]]
    print(json.dumps({"checked": len(fixtures["cases"]), "failed": failed}))


def sqlite():
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "nest3d.sqlite")
        with open(path, "wb") as handle:
            handle.write(sys.stdin.buffer.read())
        connection = sqlite3.connect(path)
        integrity = connection.execute("PRAGMA integrity_check").fetchone()[0]
        parts = connection.execute("SELECT authored_id, quantity FROM nest3d_part ORDER BY ordinal").fetchall()
        containers = connection.execute("SELECT authored_id, quantity FROM nest3d_container ORDER BY ordinal").fetchall()
        placements = connection.execute("SELECT part_id, copy, container_id, container_copy, x, y, z, pinned FROM nest3d_placement ORDER BY ordinal").fetchall()
        connection.close()
    print(json.dumps({"integrity": integrity, "parts": parts, "containers": containers, "placements": placements}))


if __name__ == "__main__":
    mode = sys.argv[1]
    if mode == "sqlite":
        sqlite()
    else:
        {"mutations": mutations, "vectors": vectors}[mode](sys.argv[2])
