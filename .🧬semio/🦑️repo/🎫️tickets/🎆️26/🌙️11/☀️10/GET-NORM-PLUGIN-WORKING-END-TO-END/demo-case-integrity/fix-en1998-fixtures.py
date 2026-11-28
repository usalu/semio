import copy, json, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from fixture_lib import *
SHOW = json.load(open(ART + "/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json"))
def template(collection, row_id): return copy.deepcopy(next(r for r in SHOW[collection] if r["id"] == row_id))
def ensure(pair, collection, row):
    for doc in pair:
        if all(r["id"] != row["id"] for r in doc[collection]): doc[collection].append(copy.deepcopy(row))
def clone(pair, collection, source, new):
    for doc in pair:
        if all(r["id"] != new for r in doc[collection]):
            row = copy.deepcopy(next((r for r in doc[collection] if r["id"] == source), None) or template(collection, source)); row["id"] = new; doc[collection].append(row)
def ensure_member(pair, source, new):
    for doc in pair:
        members = doc["buildings"][0]["members"]
        if all(m["id"] != new for m in members):
            row = copy.deepcopy(next(m for m in members if m["id"] == source)); row["id"] = new; members.append(row)
def rename(value, mapping):
    if isinstance(value, dict): return {k: rename(v, mapping) for k, v in value.items()}
    if isinstance(value, list): return [rename(v, mapping) for v in value]
    return mapping.get(value, value) if isinstance(value, str) else value
TARGET = {"change-accelerogram-building-id": "bldg-office-2", "change-assessment-supported-building-id": "bldg-office-2", "change-diaphragm-building-id": "bldg-office-2",
          "change-foundation-supported-building-id": "bldg-office-2", "change-critical-region-building-id": "bldg-office-2", "change-isolation-system-building-id": "bldg-office-2",
          "change-joint-building-id": "bldg-office-2", "change-bearing-bridge-id": "br-1-2", "change-isolation-system-bridge-id": "br-1-2", "change-pier-base-bridge-id": "br-1-2",
          "change-pier-bridge-id": "br-1-2", "change-bearing-pier-id": "pier-2", "change-pier-base-pier-id": "pier-2", "change-diaphragm-storey-id": "s2",
          "change-critical-region-member-id": "col-c2", "change-joint-beam-id": "beam-b2", "change-joint-column-id": "col-c2", "change-soil-layer-foundation-id": "fd-2",
          "change-seismic-slope-governing-layer-id": "l2", "change-tie-beam-foundation-a-id": "fd-3", "change-tie-beam-foundation-b-id": "fd-3"}
IDS = {"en1998-tie-beam-1": "tb-1", "en1998-tie-beam-2": "tb-2", "en1998-slope-1": "sl-1", "en1998-slope-2": "sl-2", "F1": "fd-1", "F2": "fd-2", "L1": "l1"}
def holder(doc, row_id):
    for collection, rows in doc.items():
        if isinstance(rows, list) and any(isinstance(r, dict) and r.get("id") == row_id for r in rows): return collection
changed = 0
for case in cases("🫨️en1998"):
    slug = re.sub(r"^[^a-z]+", "", os.path.basename(os.path.dirname(case)))
    docs = {n: load(case, n) for n in ("before", "after", "mutation", "diff", "outcome")}
    original = json.dumps(docs, sort_keys=True)
    docs = {n: rename(v, IDS) for n, v in docs.items()}
    before, after, mutation, diff = docs["before"], docs["after"], docs["mutation"], docs["diff"]
    pair = (before, after)
    if before["tieBeams"]:
        for fd in ("fd-2", "fd-3"): clone(pair, "foundations", "fd-1", fd)
    if before["slopes"] or "slope" in slug:
        for layer in ("l1", "l2"): ensure(pair, "soilLayers", template("soilLayers", layer))
    if slug == "insert-bearing": ensure(pair, "piers", template("piers", "pier-2"))
    if slug == "insert-pier-base": ensure(pair, "piers", template("piers", "pier-1"))
    target = TARGET.get(slug)
    if target is not None:
        if "building-id" in slug: clone(pair, "buildings", "bldg-office", "bldg-office-2")
        if "bridge-id" in slug: clone(pair, "bridges", "br-1", "br-1-2")
        if slug in ("change-bearing-pier-id", "change-pier-base-pier-id"):
            ensure(pair, "piers", template("piers", "pier-1")); ensure(pair, "piers", template("piers", "pier-2"))
        if slug in ("change-critical-region-member-id", "change-joint-column-id"): ensure_member(pair, "col-c1", "col-c2")
        if slug == "change-joint-beam-id": ensure_member(pair, "beam-b1", "beam-b2")
        if slug == "change-soil-layer-foundation-id": clone(pair, "foundations", "fd-1", "fd-2")
    key = next((k for k in mutation if k.startswith("new")), None)
    if key is not None and "id" in mutation and not slug.startswith(("insert", "remove")):
        field = key[3].lower() + key[4:]
        collection = holder(before, mutation["id"])
        row = next((r for r in before[collection] if r["id"] == mutation["id"]), None) if collection else None
        old = row.get(field) if row else None
        value = None
        if target is not None and row is not None:
            value = target
        elif row is not None and collection in ("tieBeams", "slopes", "piers") and old == mutation[key]:
            value = "computed" if old == "declared" else (round(old * 1.25, 10) if old else 1.0)
        if value is not None:
            mutation[key] = value
            next(r for r in after[collection] if r["id"] == mutation["id"])[field] = value
            patch = next(p for p in diff[collection]["modified"] if p["id"] == mutation["id"])["patch"]
            for k in patch: patch[k] = None
            patch[field] = value
    docs.update(before=before, after=after, mutation=mutation, diff=diff)
    if json.dumps(docs, sort_keys=True) != original:
        for name, value in docs.items(): save(case, name, value)
        changed += 1
print("changed", changed)
