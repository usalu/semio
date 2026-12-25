"""🐍️ Independent reference of `apply-batch` and `apply-arrangement` (copy): writes (`--write`) or checks the committed fixtures."""
import copy, json, pathlib, sys

ROOT = pathlib.Path(__file__).resolve()
while not (ROOT / "✏️s").is_dir():
    ROOT = ROOT.parent
FIXTURES = ROOT / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations"
BULK = FIXTURES / "🧺️bulk"

CHANGES = {"changeZoneMultiplier": ("zones", "multiplier", "newMultiplier"), "changeZoneVolume": ("zones", "volume_m3", "newVolumeM3")}
DELETES = {"deleteFenestration": "fenestrations", "deleteSurface": "surfaces"}


class Refused(Exception):
    def __init__(self, code, target):
        self.code, self.target = code, target


def compact(operations):
    groups, run = [], []
    def close():
        if run:
            shared = {k: v for k, v in run[0].items() if k != "mutation" and all(r[k] == v for r in run)}
            columns = {k: [r[k] for r in run] for k in run[0] if k != "mutation" and k not in shared}
            groups.append({"mutation": run[0]["mutation"], "count": len(run), "shared": shared, "columns": columns})
    for op in operations:
        if run and (run[0]["mutation"] != op["mutation"] or list(run[0]) != list(op)):
            close()
            run = []
        run.append(op)
    close()
    return {"mutation": "applyBatch", "groups": groups}


def expand(batch):
    return [dict({"mutation": g["mutation"]}, **g["shared"], **{k: v[i] for k, v in g["columns"].items()}) for g in batch["groups"] for i in range(g["count"])]


def find(rows, key):
    for index, row in enumerate(rows):
        if row["id"] == key:
            return index
    raise Refused("mutation.target-missing", key)


def step(model, op):
    """🪜️ Applies one mutation, answering its inverse operations."""
    kind = op["mutation"]
    if kind in CHANGES:
        family, field, name = CHANGES[kind]
        row = model[family][find(model[family], op["id"])]
        inverse = {"mutation": kind, "id": op["id"], name: row[field]}
        row[field] = op[name]
        return [inverse]
    if kind in DELETES:
        family = DELETES[kind]
        index = find(model[family], op["id"])
        return [{"mutation": "create", "family": family, "index": index, "row": model[family].pop(index)}]
    if kind == "create":
        model[op["family"]].insert(op["index"], copy.deepcopy(op["row"]))
        return []
    raise AssertionError(kind)


def apply_batch(model, batch):
    after, inverse = copy.deepcopy(model), []
    for op in expand(batch):
        inverse += step(after, op)
    return after, inverse[::-1]


def next_id(model):
    return 1 + max(row["id"] for key, rows in model.items() if isinstance(rows, list) and key != "schedules" for row in rows if "id" in row)


CARRIED = ("spaces", "people", "lighting", "equipment", "infiltrations", "mechanical_ventilations", "thermostats", "humidistats", "ideal_loads", "zone_equipment", "daylight_zones", "room_air_models", "sizing_objects")


def copy_zones(model, ids, offset):
    """🗺️ Copies of the zones: per source its zone, then each surface followed by that surface's windows; carried rows last."""
    after, fresh, zones = copy.deepcopy(model), next_id(model), []
    moved = lambda ring: [[round(p[a] + offset[a], 9) + 0.0 for a in range(3)] for p in ring]
    def add(family, row, **values):
        nonlocal fresh
        new = dict(copy.deepcopy(row), **values, id=fresh)
        if "name" in row:
            new["name"] = f"{row['name']} {fresh}"
        after[family].append(new)
        fresh += 1
        return new["id"]
    for source in sorted(ids):
        zone = add("zones", model["zones"][find(model["zones"], source)])
        zones.append((zone, source))
        for surface in [s for s in model["surfaces"] if s["zone_id"] == source]:
            host = add("surfaces", surface, zone_id=zone, vertices_m=moved(surface["vertices_m"]))
            for window in [w for w in model["fenestrations"] if w["surface_id"] == surface["id"]]:
                add("fenestrations", window, surface_id=host, vertices_m=moved(window["vertices_m"]))
    for zone, source in zones:
        for family in CARRIED:
            for row in [r for r in model[family] if r.get("zone_id") == source]:
                add(family, row, zone_id=zone)
    return after


def diff_of(before, after):
    patch = {}
    for family, rows in before.items():
        if not isinstance(rows, list) or rows == after[family]:
            continue
        old = {r["id"]: r for r in rows}
        new = {r["id"]: r for r in after[family]}
        entry = {}
        removed = [{"index": i, "key": r["id"]} for i, r in enumerate(rows) if r["id"] not in new]
        inserted = [{"index": i, "row": r} for i, r in enumerate(after[family]) if r["id"] not in old]
        modified = [dict({"id": k}, **{f: v for f, v in new[k].items() if old[k][f] != v}) for k in sorted(old) if k in new and old[k] != new[k]]
        for name, value in (("removed", removed), ("inserted", inserted), ("modified", modified)):
            if value:
                entry[name] = value
        patch[family] = entry
    return {"model": patch} if patch else {}


def base():
    snapshot = json.loads((FIXTURES / "🧭️selection/↔️move/✅️translates/📸️snapshot/⬅️before/🔣️.json").read_text())
    zone = snapshot["model"]["zones"][0]
    snapshot["model"]["zones"] += [dict(zone, id=i, name=f"ZONE {i}") for i in (2, 3)]
    return snapshot


def cases():
    """🧫️ `(directory, mutation, outcome)`."""
    op = lambda kind, **inputs: dict(mutation=kind, **inputs)
    applied = {"status": "applied", "messages": []}
    return [
        ("🧾️apply-batch/✅️edits", compact([op("changeZoneMultiplier", id=i, newMultiplier=4) for i in (1, 2, 3)] + [op("changeZoneVolume", id=i, newVolumeM3=v) for i, v in ((1, 72.0), (3, 96.0))]), applied),
        ("🧾️apply-batch/✅️deletes", compact([op("deleteFenestration", id=i) for i in (70, 71)] + [op("deleteSurface", id=i) for i in (10, 11)]), applied),
        ("🧾️apply-batch/⛔️missing", compact([op("changeZoneMultiplier", id=i, newMultiplier=4) for i in (1, 99)]), {"status": "rejected", "code": "mutation.target-missing", "path": ["99"]}),
        ("🗺️apply-arrangement/✅️copies", {"mutation": "applyArrangement", "ids": [1], "arrangement": {"kind": "copy", "offsetM": [20.0, 0.0, 0.0]}}, applied),
    ]


def main(write):
    failures = 0
    for directory, mutation, outcome in cases():
        before = base()
        after = copy.deepcopy(before)
        inverse = None
        try:
            if mutation["mutation"] == "applyBatch":
                assert compact(expand(mutation)) == mutation
                after["model"], steps = apply_batch(before["model"], mutation)
                undone = copy.deepcopy(after["model"])
                for one in steps:
                    step(undone, one)
                assert undone == before["model"], directory
                if all(s["mutation"] != "create" for s in steps):
                    inverse = compact(steps)
            else:
                after["model"] = copy_zones(before["model"], mutation["ids"], mutation["arrangement"]["offsetM"])
        except Refused as refused:
            assert outcome == {"status": "rejected", "code": refused.code, "path": [str(refused.target)]}
            after = before
        documents = {"🦠️mutation": mutation, "📸️snapshot/⬅️before": before, "📸️snapshot/➡️after": after, "🔺️diff": diff_of(before["model"], after["model"]), "🎯️outcome": outcome}
        if inverse:
            documents["↩️inverse"] = inverse
        for leaf, value in documents.items():
            path = BULK / directory / leaf / "🔣️.json"
            if write:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")
            elif json.loads(path.read_text()) != value:
                failures += 1
                print("differs:", path)
    print(f"{len(cases())} cases, {failures} differences")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main("--write" in sys.argv)
