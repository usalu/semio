"""🔮️ A second implementation of the `s.nest.nest3d` editing algebra and a third-party SQLite reader (CPython's sqlite3).

`python3 🐍️.py mutations <fixtures.json>` recomputes every case from its base and compares with the committed `after`.
`python3 🐍️.py vectors <mutations folder>` recomputes `after`, sparse delta and outcome of every committed vector and undoes each with its own inverse.
`python3 🐍️.py sqlite` reads database bytes from stdin and prints the stored rows as JSON.
"""
import copy
import hashlib
import json
import math
import os
import pathlib
import sqlite3
import sys
import tempfile


def order(document):
    document["parts"].sort(key=lambda row: row["id"])
    document["containers"].sort(key=lambda row: row["id"])
    document["placements"].sort(key=lambda row: (row["partId"], row["copy"]))
    document["waitingReservations"].sort(key=key)
    return document


def quantity(rows, identity):
    return next((row["quantity"] for row in rows if row["id"] == identity), 0)


def fits(document, placement):
    return placement["copy"] < quantity(document["parts"], placement["partId"]) and placement["containerCopy"] < quantity(document["containers"], placement["containerId"])


def key(row):
    return (row["partId"], row["copy"])


def inventory_source(row, part):
    fields = ["id", "label", "shape", "quantity", "priority", "value", "mass", "centreOfMass", "orientation", "stackable", "maxLoad", "fragile", "group", "unloadOrder", "clearance", "allowedContainerIds", "material", "color"] if part else ["id", "label", "shape", "obstacles", "quantity", "cost", "maxMass", "wallClearance", "loadingSide", "material"]
    defaults = {"priority": 0, "value": 0.0, "mass": 0.0, "orientation": "Upright", "stackable": False, "fragile": False} if part else {"obstacles": [], "cost": 0.0, "wallClearance": 0.0, "loadingSide": "Top"}
    floats = {"value", "mass", "maxLoad", "clearance", "cost", "maxMass", "wallClearance"}
    canonical = {}
    for field in fields:
        value = row.get(field, defaults.get(field))
        if value is None or (field == "allowedContainerIds" and not value): continue
        if field in floats: value = float(value)
        if field == "centreOfMass": value = [float(v) for v in value]
        if field == "shape":
            value = copy.deepcopy(value)
            for name in ("width", "depth", "height", "radius"):
                if name in value: value[name] = float(value[name])
            if "positions" in value: value["positions"] = [float(v) for v in value["positions"]]
            if "scale" in value: value["scale"] = [float(v) for v in value["scale"]]
        if field == "obstacles": value = [{k: (v if k == "id" else float(v)) for k, v in obstacle.items()} for obstacle in value]
        canonical[field] = value
    encoded = json.dumps(canonical, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    return "nest3d-kind-v1:" + hashlib.sha256(b"semio.nest.3d.kind.v1\0" + encoded).hexdigest()


def packing_source(document):
    def source(row):
        encoded = json.dumps(row, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        return "nest3d-kind-v1:" + hashlib.sha256(b"semio.nest.3d.kind.v1\0" + encoded).hexdigest()
    rules = document["rules"]
    fields = ["clearance", "objective", "minSupportRatio", "gravity", "balance", "lifoUnload", "noInterlocking", "cavityNesting", "workLimit", "seed", "targetVolume", "searchLanes", "stallRounds"]
    floats = {"clearance", "minSupportRatio", "targetVolume"}
    rules = {k: (float(rules[k]) if k in floats else rules[k]) for k in fields if k in rules and rules[k] is not None}
    if "balance" in rules: rules["balance"] = {k: float(rules["balance"][k]) for k in ("maxOffsetX", "maxOffsetY")}
    digest = hashlib.sha256(b"semio.nest.3d.packing.v1\0")
    digest.update(source(rules).encode())
    for field in ("parts", "containers", "placements", "waitingReservations"):
        rows = document.get(field, [])
        digest.update(len(rows).to_bytes(8, "little"))
        for row in rows:
            if field == "parts": value = inventory_source(row, True)
            elif field == "containers": value = inventory_source(row, False)
            elif field == "placements":
                pose = {k: float(row["pose"][k]) for k in ("x", "y", "z", "qx", "qy", "qz", "qw")}
                value = source({"partId": row["partId"], "copy": row["copy"], "containerId": row["containerId"], "containerCopy": row["containerCopy"], "pose": pose, "pinned": row["pinned"]})
            else: value = source({"partId": row["partId"], "copy": row["copy"]})
            digest.update(value.encode())
    return "nest3d-packing-v1:" + digest.hexdigest()


def counterpart_sources(document, rows, creating_part):
    reference, table = ("containerId", "containers") if creating_part else ("partId", "parts")
    owners = {row["id"]: row for row in document[table]}
    ids = sorted({row[reference] for row in rows})
    if any(identity not in owners for identity in ids): return None
    return [inventory_source(owners[identity], not creating_part) for identity in ids]


def owner_plan(base, mutation):
    document = copy.deepcopy(base)
    kind = mutation["mutation"]
    part = kind.endswith("Part")
    table = "parts" if part else "containers"
    field = "part" if part else "container"
    reference = "partId" if part else "containerId"
    if kind.startswith("create"):
        row = mutation[field]
        if any(old["id"] == row["id"] for old in document[table]): return None
        if counterpart_sources(document, mutation["placements"], part) != mutation["counterpartSources"]: return None
        document[table].append(copy.deepcopy(row))
        keys = {key(placement) for placement in document["placements"]}
        for placement in mutation["placements"]:
            if placement[reference] != row["id"] or key(placement) in keys or not fits(document, placement): return None
            keys.add(key(placement))
        document["placements"].extend(copy.deepcopy(mutation["placements"]))
        if part:
            for reservation in mutation.get("reservations", []):
                if reservation["partId"] != row["id"] or reservation["copy"] >= row["quantity"] or key(reservation) in keys: return None
                keys.add(key(reservation))
            document["waitingReservations"].extend(copy.deepcopy(mutation.get("reservations", [])))
    else:
        owner = next((row for row in document[table] if row["id"] == mutation["id"]), None)
        if owner is None: return None
        affected = [row for row in document["placements"] if row[reference] == mutation["id"]]
        reservations = [key_row for key_row in document["waitingReservations"] if key_row["partId"] == mutation["id"]] if part else []
        if part and (("expected" in mutation) != ("expectedReservations" in mutation) or ("expectedReservations" in mutation and sorted(mutation["expectedReservations"], key=key) != reservations)): return None
        if ("expected" in mutation) != ("expectedPlacements" in mutation): return None
        if "expected" in mutation and (mutation["expected"] != owner or sorted(mutation["expectedPlacements"], key=key) != affected): return None
        document[table] = [row for row in document[table] if row["id"] != mutation["id"]]
        document["placements"] = [row for row in document["placements"] if row[reference] != mutation["id"]]
        if part: document["waitingReservations"] = [row for row in document["waitingReservations"] if row["partId"] != mutation["id"]]
    return order(document)


def quantity_plan(base, mutation):
    document = copy.deepcopy(base)
    part = mutation["mutation"] == "setPartQuantity"
    row = next((row for row in document["parts" if part else "containers"] if row["id"] == mutation["id"]), None)
    if row is None or row["quantity"] != mutation["expected"] or mutation["quantity"] == mutation["expected"]: return None
    def affected(placement):
        return (placement["partId"] if part else placement["containerId"]) == mutation["id"] and (placement["copy"] if part else placement["containerCopy"]) >= mutation["quantity"]
    if mutation["quantity"] < mutation["expected"]:
        removed = [placement for placement in document["placements"] if affected(placement)]
        if mutation["restore"] or ("expectedPruned" in mutation and sorted(mutation["expectedPruned"], key=key) != removed): return None
        document["placements"] = [placement for placement in document["placements"] if not affected(placement)]
        if part:
            removed_res = [k for k in document["waitingReservations"] if k["partId"] == mutation["id"] and k["copy"] >= mutation["quantity"]]
            if mutation.get("restoreReservations") or ("expectedPrunedReservations" in mutation and sorted(mutation["expectedPrunedReservations"], key=key) != removed_res): return None
            document["waitingReservations"] = [k for k in document["waitingReservations"] if k not in removed_res]
    else:
        if "expectedPruned" in mutation: return None
        keys = {key(placement) for placement in document["placements"]}
        for placement in mutation["restore"]:
            index = placement["copy"] if part else placement["containerCopy"]
            target = placement["partId"] if part else placement["containerId"]
            other = quantity(document["containers"], placement["containerId"]) > placement["containerCopy"] if part else quantity(document["parts"], placement["partId"]) > placement["copy"]
            if target != mutation["id"] or not mutation["expected"] <= index < mutation["quantity"] or not other or key(placement) in keys: return None
            keys.add(key(placement))
        document["placements"].extend(copy.deepcopy(mutation["restore"]))
        if part:
            if "expectedPrunedReservations" in mutation: return None
            keys.update(key(k) for k in document["waitingReservations"])
            for k in mutation.get("restoreReservations", []):
                if k["partId"] != mutation["id"] or not mutation["expected"] <= k["copy"] < mutation["quantity"] or key(k) in keys: return None
                keys.add(key(k))
            document["waitingReservations"].extend(copy.deepcopy(mutation.get("restoreReservations", [])))
    row["quantity"] = mutation["quantity"]
    return order(document)


def part_metadata(row):
    return {key: copy.deepcopy(value) for key, value in row.items() if key not in ("id", "shape", "quantity")}


def container_metadata(row):
    return {key: copy.deepcopy(value) for key, value in row.items() if key not in ("id", "shape", "quantity", "obstacles")}


def copy_state_plan(base, mutation):
    if mutation.get("packingSource") is not None and mutation["packingSource"] != packing_source(base): return None
    document = copy.deepcopy(base)
    keys = set()
    part_ids, container_ids = set(), set()
    for change in mutation["changes"]:
        identity = key(change["key"])
        if identity in keys or identity[1] >= quantity(document["parts"], identity[0]): return None
        keys.add(identity); part_ids.add(identity[0])
        row = next((p for p in document["placements"] if key(p) == identity), None)
        state = {"kind": "placed", "placement": row} if row else {"kind": "reserved" if any(key(k) == identity for k in document["waitingReservations"]) else "waiting"}
        if state != change["expected"]: return None
        for candidate in (change["expected"], change["replacement"]):
            if candidate["kind"] == "placed":
                p = candidate["placement"]
                if key(p) != identity or not fits(document, p): return None
                container_ids.add(p["containerId"])
    ps = [inventory_source(next(row for row in document["parts"] if row["id"] == identity), True) for identity in sorted(part_ids)]
    cs = [inventory_source(next(row for row in document["containers"] if row["id"] == identity), False) for identity in sorted(container_ids)]
    if mutation.get("partSources", ps) != ps or mutation.get("containerSources", cs) != cs: return None
    document["placements"] = [p for p in document["placements"] if key(p) not in keys]
    document["waitingReservations"] = [k for k in document["waitingReservations"] if key(k) not in keys]
    for change in mutation["changes"]:
        state = change["replacement"]
        if state["kind"] == "placed": document["placements"].append(copy.deepcopy(state["placement"]))
        if state["kind"] == "reserved": document["waitingReservations"].append(copy.deepcopy(change["key"]))
    return order(document)


def obstacle_plan(document, mutation):
    """🚧️ Resolves one guarded obstacle edit in the target's authored order."""
    container = next((row for row in document["containers"] if row["id"] == mutation["containerId"]), None)
    if container is None:
        return None
    rows = container.get("obstacles", [])
    identity = mutation["obstacleId"]
    by_id = {row["id"]: index for index, row in enumerate(rows)}
    index = by_id.get(identity)
    current = rows[index] if index is not None else None
    replacement = mutation.get("replacement")
    anchor = mutation.get("before")
    if not identity or current != mutation.get("expected"):
        return None
    if replacement is not None and (replacement["id"] != identity or not all(math.isfinite(replacement[field]) for field in ("x", "y", "z", "width", "depth", "height")) or any(replacement[field] <= 0 for field in ("width", "depth", "height"))):
        return None
    if anchor is not None and (current is not None or replacement is None or anchor not in by_id):
        return None
    updated = copy.deepcopy(rows)
    inverse_anchor = None
    if index is not None:
        if replacement is None:
            if index + 1 < len(rows):
                inverse_anchor = rows[index + 1]["id"]
            del updated[index]
        else:
            updated[index] = copy.deepcopy(replacement)
    elif replacement is not None:
        updated.insert(by_id.get(anchor, len(rows)), copy.deepcopy(replacement))
    return container, updated, inverse_anchor


def rule_plan(base, edit):
    fields = {"clearance", "objective", "minSupportRatio", "gravity", "balance", "balanceX", "balanceY", "lifoUnload", "noInterlocking", "cavityNesting", "workLimit", "seed", "targetVolume", "searchLanes", "stallRounds"}
    field = edit["kind"]
    if field not in fields: return None
    rules = copy.deepcopy(base["rules"])
    axis = {"balanceX": "maxOffsetX", "balanceY": "maxOffsetY"}.get(field)
    if axis:
        target = rules.get("balance")
        if target is None: return None
        name = axis
    else:
        target, name = rules, field
    if target.get(name) != edit["expected"]: return None
    if edit["replacement"] is None:
        if field not in {"balance", "workLimit", "targetVolume", "searchLanes", "stallRounds"}: return None
        target.pop(name, None)
    else:
        target[name] = copy.deepcopy(edit["replacement"])
    def nonnegative(value): return isinstance(value, (int, float)) and math.isfinite(value) and value >= 0
    balance = rules.get("balance")
    volume = rules.get("targetVolume")
    lanes, rounds = rules.get("searchLanes"), rules.get("stallRounds")
    if not nonnegative(rules["clearance"]) or not 0 <= rules["minSupportRatio"] <= 1 or (balance is not None and not all(nonnegative(balance.get(k)) for k in ("maxOffsetX", "maxOffsetY"))): return None
    if volume is not None and (not nonnegative(volume) or volume == 0): return None
    if rules["objective"] == "SubsetSum" and volume is None: return None
    if lanes is not None and not 1 <= lanes <= 16: return None
    if rounds is not None and not 1 <= rounds <= 10000: return None
    return rules


def apply(base, mutation):
    document = copy.deepcopy(base)
    kind = mutation["mutation"]
    if kind == "changeCopyStates": return copy_state_plan(base, mutation) or document
    if kind == "changeObstacle":
        planned = obstacle_plan(document, mutation)
        if planned is not None:
            container, updated, _ = planned
            container["obstacles"] = updated
        return document
    if kind in ("createPart", "deletePart", "createContainer", "deleteContainer"):
        return owner_plan(base, mutation) or document
    if kind in ("setPartQuantity", "setContainerQuantity"):
        return quantity_plan(base, mutation) or document
    if kind == "setContainerMetadata":
        row = next((row for row in document["containers"] if row["id"] == mutation["id"]), None)
        if row is not None and container_metadata(row) == mutation["expected"]:
            for field in list(row):
                if field not in ("id", "shape", "quantity", "obstacles"): del row[field]
            row.update(copy.deepcopy(mutation["metadata"]))
        return order(document)
    if kind == "setPartMetadata":
        row = next((row for row in document["parts"] if row["id"] == mutation["id"]), None)
        if row is not None and part_metadata(row) == mutation["expected"]:
            for field in list(row):
                if field not in ("id", "shape", "quantity"): del row[field]
            row.update(copy.deepcopy(mutation["metadata"]))
        return order(document)
    if kind == "scaleMeshContainer":
        row = next((row for row in document["containers"] if row["id"] == mutation["id"]), None)
        shape = row and row["shape"]
        if shape and shape.get("kind") == "mesh" and shape.get("sourceId") == mutation["expectedSourceId"] and shape.get("scale") == mutation["expectedScale"] and all(isinstance(v, (int, float)) and 0 < v < float("inf") for v in mutation["scale"]):
            shape["scale"] = list(mutation["scale"])
        return order(document)
    if kind == "changePart":
        row = next((row for row in document["parts"] if row["id"] == mutation["id"]), None)
        if row is not None and row["shape"] == mutation["expected"]: row["shape"] = copy.deepcopy(mutation["shape"])
        return order(document)
    if kind in ("changeContainer", "resizeContainer"):
        row = next((row for row in document["containers"] if row["id"] == mutation["id"]), None)
        old_kind = mutation["expected"].get("kind")
        primitive_resize = old_kind in ("box", "cylinder") and old_kind == mutation["shape"].get("kind")
        if row is not None and row["shape"] == mutation["expected"] and (kind == "changeContainer" or primitive_resize):
            row["shape"] = copy.deepcopy(mutation["shape"])
        return order(document)
    if kind == "changePlacement":
        expected, replacement = mutation.get("expected"), mutation.get("replacement")
        row = expected or replacement
        if row is None or (expected and replacement and key(expected) != key(replacement)) or next((old for old in document["placements"] if key(old) == key(row)), None) != expected or (replacement and not fits(document, replacement)):
            return document
        document["placements"] = [old for old in document["placements"] if key(old) != key(row)] + ([replacement] if replacement else [])
        return order(document)
    verb = next(v for v in ("create", "delete", "change", "move", "set", "pin", "unpin", "unplace", "replace") if kind.startswith(v))
    noun = kind[len(verb):]
    if verb in ("create", "delete", "change") and noun != "Rules":
        table = "parts" if noun == "Part" else "containers"
        row = mutation.get(noun.lower())
        identity = row["id"] if row else mutation["id"]
        exists = any(item["id"] == identity for item in document[table])
        if exists == (verb == "create"):
            return document
        if verb == "change":
            previous = next(item for item in document[table] if item["id"] == identity)
            row = copy.deepcopy(row)
            row["quantity"] = previous["quantity"]
            if kind == "changePart":
                row = {"id": row["id"], "shape": row["shape"], "quantity": row["quantity"], **part_metadata(previous)}
        document[table] = [item for item in document[table] if item["id"] != identity] + ([] if verb == "delete" else [row])
        if verb == "delete": document["placements"] = [item for item in document["placements"] if fits(document, item)]
    elif kind == "changeRules":
        rules = rule_plan(base, mutation["edit"])
        if rules is not None: document["rules"] = rules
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


def rules_delta(before, after):
    fields = ["clearance", "objective", "minSupportRatio", "gravity", "lifoUnload", "noInterlocking", "cavityNesting", "workLimit", "seed", "targetVolume", "searchLanes", "stallRounds"]
    edits = [{"kind": field, "expected": before.get(field), "replacement": after.get(field)} for field in fields if before.get(field) != after.get(field)]
    old, new = before.get("balance"), after.get("balance")
    if old is not None and new is not None:
        for field, axis in (("balanceX", "maxOffsetX"), ("balanceY", "maxOffsetY")):
            if old[axis] != new[axis]: edits.append({"kind": field, "expected": old[axis], "replacement": new[axis]})
    elif old != new:
        edits.append({"kind": "balance", "expected": old, "replacement": new})
    return {"edits": edits} if edits else None


def delta(before, after, mutation=None):
    lists = {name: rows_delta(before[name], after[name]) for name in ("parts", "containers", "placements", "waitingReservations")}
    if mutation and mutation["mutation"] == "changeObstacle" and before != after:
        obstacle = {"id": mutation["obstacleId"]}
        obstacle.update({field: mutation[field] for field in ("before", "replacement") if field in mutation})
        lists["containers"]["modified"] = [{"id": mutation["containerId"], "patch": {"obstacles": [obstacle]}}]
    if mutation and mutation["mutation"] == "changePart" and before != after:
        lists["parts"]["modified"] = [{"id": mutation["id"], "patch": {"shape": mutation["shape"]}}]
    if mutation and mutation["mutation"] in ("setPartQuantity", "setContainerQuantity") and before != after:
        table = "parts" if mutation["mutation"] == "setPartQuantity" else "containers"
        lists[table]["modified"] = [{"id": mutation["id"], "patch": {"quantity": mutation["quantity"]}}]
    if mutation and mutation["mutation"] in ("changeContainer", "resizeContainer") and before != after:
        lists["containers"]["modified"] = [{"id": mutation["id"], "patch": {"shape": mutation["shape"]}}]
    if mutation and mutation["mutation"] == "setContainerMetadata" and before != after:
        lists["containers"]["modified"] = [{"id": mutation["id"], "patch": {"metadata": mutation["metadata"]}}]
    if mutation and mutation["mutation"] == "setPartMetadata" and before != after:
        lists["parts"]["modified"] = [{"id": mutation["id"], "patch": {"metadata": mutation["metadata"]}}]
    if mutation and mutation["mutation"] == "scaleMeshContainer" and before != after:
        lists["containers"]["modified"] = [{"id": mutation["id"], "patch": {"meshScale": mutation["scale"]}}]
    rules = rules_delta(before["rules"], after["rules"])
    if rules and mutation and mutation["mutation"] == "changeRules": rules = {"edits": [copy.deepcopy(mutation["edit"])]}
    return {"rules": rules, **lists}


def refused(level, code):
    return {"status": "rejected", "messages": [{"level": level, "code": code}]}


def outcome(before, mutation, after):
    kind = mutation["mutation"]
    if kind == "changeRules":
        if rule_plan(before, mutation["edit"]) is None: return refused("fatal", "mutation.invariant")
        return refused("warning", "mutation.no-op") if before == after else {"status": "applied"}
    if kind == "changeObstacle":
        if not any(row["id"] == mutation["containerId"] for row in before["containers"]):
            return refused("error", "mutation.target-missing")
        if obstacle_plan(before, mutation) is None:
            return refused("fatal", "mutation.invariant")
        return refused("warning", "mutation.no-op") if before == after else {"status": "applied"}
    if kind == "changeCopyStates":
        planned = copy_state_plan(before, mutation)
        return refused("fatal", "mutation.invariant") if planned is None else refused("warning", "mutation.no-op") if planned == before else {"status": "applied"}
    if kind in ("createPart", "deletePart", "createContainer", "deleteContainer"):
        part = kind.endswith("Part")
        row = mutation.get("part" if part else "container")
        identity = row["id"] if row else mutation["id"]
        exists = any(item["id"] == identity for item in before["parts" if part else "containers"])
        if kind.startswith("create") and exists: return refused("fatal", "mutation.duplicate-id")
        if kind.startswith("delete") and not exists: return refused("error", "mutation.target-missing")
        return {"status": "applied"} if owner_plan(before, mutation) is not None else refused("fatal", "mutation.invariant")
    if kind in ("setPartQuantity", "setContainerQuantity"):
        row = next((row for row in before["parts" if kind == "setPartQuantity" else "containers"] if row["id"] == mutation["id"]), None)
        if row is None: return refused("error", "mutation.target-missing")
        if row["quantity"] == mutation["expected"] == mutation["quantity"] and not mutation["restore"] and "expectedPruned" not in mutation: return refused("warning", "mutation.no-op")
        return {"status": "applied"} if quantity_plan(before, mutation) is not None else refused("fatal", "mutation.invariant")
    if kind == "setContainerMetadata":
        row = next((row for row in before["containers"] if row["id"] == mutation["id"]), None)
        if row is None: return refused("error", "mutation.target-missing")
        if container_metadata(row) != mutation["expected"]: return refused("fatal", "mutation.invariant")
        return refused("warning", "mutation.no-op") if before == after else {"status": "applied"}
    if kind == "setPartMetadata":
        row = next((row for row in before["parts"] if row["id"] == mutation["id"]), None)
        if row is None: return refused("error", "mutation.target-missing")
        if part_metadata(row) != mutation["expected"]: return refused("fatal", "mutation.invariant")
        return refused("warning", "mutation.no-op") if before == after else {"status": "applied"}
    if kind == "scaleMeshContainer":
        row = next((row for row in before["containers"] if row["id"] == mutation["id"]), None)
        if row is None: return refused("error", "mutation.target-missing")
        shape = row["shape"]
        if shape.get("kind") != "mesh" or shape.get("sourceId") != mutation["expectedSourceId"] or shape.get("scale") != mutation["expectedScale"]: return refused("fatal", "mutation.invariant")
        return refused("warning", "mutation.no-op") if before == after else {"status": "applied"}
    if kind == "resizeContainer":
        row = next((row for row in before["containers"] if row["id"] == mutation["id"]), None)
        if row is None: return refused("error", "mutation.target-missing")
        if mutation["expected"].get("kind") not in ("box", "cylinder") or mutation["expected"].get("kind") != mutation["shape"].get("kind") or row["shape"] != mutation["expected"]: return refused("fatal", "mutation.invariant")
        return refused("warning", "mutation.no-op") if before == after else {"status": "applied"}
    if kind == "changePlacement":
        if before == after:
            expected, replacement = mutation.get("expected"), mutation.get("replacement")
            row = expected or replacement
            valid = row is not None and (not expected or not replacement or key(expected) == key(replacement)) and next((old for old in before["placements"] if key(old) == key(row)), None) == expected and (not replacement or fits(before, replacement))
            return refused("warning", "mutation.no-op") if valid else refused("fatal", "mutation.invariant")
        return {"status": "applied"}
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
    if kind == "changeObstacle":
        planned = obstacle_plan(before, mutation)
        if planned is None or planned[1] == planned[0].get("obstacles", []):
            return []
        step = {"mutation": kind, "containerId": mutation["containerId"], "obstacleId": mutation["obstacleId"]}
        if "replacement" in mutation:
            step["expected"] = mutation["replacement"]
        if "expected" in mutation:
            step["replacement"] = mutation["expected"]
        if planned[2] is not None:
            step["before"] = planned[2]
        return [step]
    if kind == "changeCopyStates":
        if copy_state_plan(before, mutation) in (None, before): return []
        return [{"mutation": kind, "changes": [{"key": c["key"], "expected": c["replacement"], "replacement": c["expected"]} for c in mutation["changes"]]}]
    if kind in ("createPart", "deletePart", "createContainer", "deleteContainer"):
        if owner_plan(before, mutation) is None: return []
        part = kind.endswith("Part")
        field = "part" if part else "container"
        table = "parts" if part else "containers"
        reference = "partId" if part else "containerId"
        if kind.startswith("create"):
            result = {"mutation": "delete" + ("Part" if part else "Container"), "id": mutation[field]["id"], "expected": mutation[field], "expectedPlacements": sorted(mutation["placements"], key=key)}
            if part: result["expectedReservations"] = sorted(mutation.get("reservations", []), key=key)
            return [result]
        owner = next(row for row in before[table] if row["id"] == mutation["id"])
        removed = [row for row in before["placements"] if row[reference] == mutation["id"]]
        result = {"mutation": "create" + ("Part" if part else "Container"), field: owner, "placements": removed, "counterpartSources": counterpart_sources(before, removed, part)}
        if part: result["reservations"] = [k for k in before["waitingReservations"] if k["partId"] == mutation["id"]]
        return [result]
    if kind == "setContainerMetadata":
        row = next((row for row in before["containers"] if row["id"] == mutation["id"]), None)
        if row is None or container_metadata(row) != mutation["expected"] or mutation["expected"] == mutation["metadata"]: return []
        return [{"mutation": "setContainerMetadata", "id": mutation["id"], "expected": mutation["metadata"], "metadata": mutation["expected"]}]
    if kind == "setPartMetadata":
        row = next((row for row in before["parts"] if row["id"] == mutation["id"]), None)
        if row is None or part_metadata(row) != mutation["expected"] or mutation["expected"] == mutation["metadata"]: return []
        return [{"mutation": "setPartMetadata", "id": mutation["id"], "expected": mutation["metadata"], "metadata": mutation["expected"]}]
    if kind in ("setPartQuantity", "setContainerQuantity"):
        if quantity_plan(before, mutation) is None: return []
        part = kind == "setPartQuantity"
        removed = [row for row in before["placements"] if (row["partId"] if part else row["containerId"]) == mutation["id"] and (row["copy"] if part else row["containerCopy"]) >= mutation["quantity"]]
        result = {"mutation": kind, "id": mutation["id"], "expected": mutation["quantity"], "quantity": mutation["expected"], "restore": removed if mutation["quantity"] < mutation["expected"] else []}
        if part:
            result["restoreReservations"] = [k for k in before["waitingReservations"] if k["partId"] == mutation["id"] and k["copy"] >= mutation["quantity"]] if mutation["quantity"] < mutation["expected"] else []
            if mutation["quantity"] > mutation["expected"]: result["expectedPrunedReservations"] = sorted(mutation.get("restoreReservations", []), key=key)
        if mutation["quantity"] > mutation["expected"]: result["expectedPruned"] = sorted(mutation["restore"], key=key)
        return [result]
    if kind == "scaleMeshContainer":
        if apply(before, mutation) == before: return []
        return [{"mutation": kind, "id": mutation["id"], "expectedSourceId": mutation["expectedSourceId"], "expectedScale": mutation["scale"], "scale": mutation["expectedScale"]}]
    if kind in ("changePart", "changeContainer", "resizeContainer"):
        if apply(before, mutation) == before: return []
        return [{"mutation": kind, "id": mutation["id"], "expected": mutation["shape"], "shape": mutation["expected"]}]
    if kind == "changePlacement":
        if apply(before, mutation) == before:
            return []
        return [{"mutation": kind, **({"expected": mutation["replacement"]} if "replacement" in mutation else {}), **({"replacement": mutation["expected"]} if "expected" in mutation else {})}]
    restore = lambda rows: [{"mutation": "movePlacements", "placements": rows}] if rows else []
    if kind in ("createPart", "createContainer"):
        noun = kind[len("create"):]
        identity = mutation[noun.lower()]["id"]
        exists = any(row["id"] == identity for row in before[noun.lower() + "s"])
        return [] if exists else [{"mutation": "delete" + noun, "id": identity}]
    if kind in ("deletePart", "deleteContainer"):
        verb, noun = ("delete", kind[6:]) if kind.startswith("delete") else ("change", kind[6:])
        table, reference = noun.lower() + "s", noun.lower() + "Id"
        identity = mutation["id"] if verb == "delete" else mutation[noun.lower()]["id"]
        old = next((row for row in before[table] if row["id"] == identity), None)
        if old is None:
            return []
        if verb == "change": return [] if apply(before, mutation) == before else [{"mutation": kind, noun.lower(): old}]
        number = "copy" if noun == "Part" else "containerCopy"
        lost = [row for row in before["placements"] if row[reference] == identity and (verb == "delete" or row[number] >= mutation[noun.lower()]["quantity"])]
        return restore(lost) + [{"mutation": ("create" if verb == "delete" else "change") + noun, noun.lower(): old}]
    if kind == "changeRules":
        if rule_plan(before, mutation["edit"]) is None or apply(before, mutation) == before: return []
        edit = mutation["edit"]
        return [{"mutation": kind, "edit": {"kind": edit["kind"], "expected": copy.deepcopy(edit["replacement"]), "replacement": copy.deepcopy(edit["expected"])}}]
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
        ok = computed == after and delta(before, computed, mutation) == read("🔺️diff") and outcome(before, mutation, computed) == read("🎯️outcome") and (undone == before or read("🎯️outcome")["status"] == "rejected")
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
    if mode == "packing-source":
        print(json.dumps(packing_source(json.load(sys.stdin))))
    elif mode == "sqlite":
        sqlite()
    else:
        {"mutations": mutations, "vectors": vectors}[mode](sys.argv[2])
