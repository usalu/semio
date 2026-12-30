from pathlib import Path
import hashlib
import json
import struct

root = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
fixtures = next(root.glob("*tests/*fixtures"))
fixture = json.loads((fixtures/"linear-result-wire.json").read_text())
empty_rows = {"placements": [], "unplaced": []}
source, run = fixture["stage"]["source"], fixture["stage"]["runId"]
identity = {"runId": run, "source": source}
previous = fixture["stored"]
result = previous["result"]
empty = {**identity, "placementTotal": len(result["placements"]), "unplacedTotal": len(result["unplaced"]), "result": empty_rows}
partial = fixture["stage"]
complete = {**empty, "result": result}
base = {**fixture["base"], "linearResult": previous}
installed = {**base, "linearResult": {**identity, "result": result}}
stage = lambda data: {**base, "linearStage": data}
rows = {"removed": [], "inserted": [], "moved": [], "modified": []}
def diff(**fields):
    return {"rules":None,"parts":rows,"stock":rows,"placements":rows,**{name:{"value":value} for name,value in fields.items()}}

def digest(placements, unplaced):
    hash = hashlib.sha256(b"semio.nest.linear-result.v1" + bytes([0]))
    def add_key(instance):
        part = instance["partId"].encode("utf-8")
        hash.update(struct.pack(">Q", len(part)))
        hash.update(part)
        hash.update(struct.pack(">I", instance["copy"]))
    hash.update(struct.pack(">Q", len(placements)))
    for row in placements:
        add_key(row["instance"])
        for value in (row["distance"], *row["translation"], row["angle"]):
            hash.update(struct.pack(">d", value or 0.0))
    hash.update(struct.pack(">Q", len(unplaced)))
    for instance in unplaced:
        add_key(instance)
    return "linear-result-v1:" + hash.hexdigest()

def splice(placement_offset, unplaced_offset, remove_placements, remove_unplaced, added):
    edit = {**identity, "placementOffset": placement_offset, "unplacedOffset": unplaced_offset,
            "removePlacements": remove_placements, "removeUnplaced": remove_unplaced, **added}
    return {**diff(), "linearStageEdits": [edit]}

cases = [
    ("🏁️begin-linear-result", "BeginLinearResult", {**identity, "placements": 2, "unplaced": 1}, base, stage(empty), diff(linearStage=empty)),
    ("📦️append-linear-result", "AppendLinearResult", {**identity, "placementOffset": 0, "unplacedOffset": 0, **partial["result"]}, stage(empty), stage(partial), splice(0, 0, 0, 0, partial['result'])),
    ("🔒️seal-linear-result", "SealLinearResult", identity, stage(complete), installed, diff(linearResult=installed["linearResult"], linearStage=None)),
    ("🧹️clear-linear-stage", "ClearLinearStage", identity, stage(empty), base, diff(linearStage=None)),
    ("✂️truncate-linear-stage", "TruncateLinearStage", {**identity, "placementOffset": 1, "unplacedOffset": 1, "expectedPlacements": 2, "expectedUnplaced": 1, "expectedTail": digest(result["placements"][1:], [])}, stage(complete), stage(partial), splice(1, 1, 1, 0, empty_rows)),
    ("↩️unseal-linear-result", "UnsealLinearResult", {**identity, "previous": previous, "expectedResult": digest(result["placements"], result["unplaced"])}, installed, stage(complete), diff(linearResult=previous, linearStage=complete)),
]
plan_slide = json.loads(json.dumps(fixture["base"]))
plan_slide["rules"]["linear"]["gap"] += 0.25
cases.extend([
    ("📏️change-linear", "ChangeLinear", {"expected":fixture["base"]["rules"]["linear"],"replacement":plan_slide["rules"]["linear"]},fixture["base"],plan_slide,{**diff(), "rules":plan_slide["rules"]}),
])
planar = json.loads(next(root.glob("*scene/*tests/*fixtures/🔣️.json")).read_text())["document"]
stock = planar["stock"][0]
before_size = stock["outline"]["Rectangle"]
after_size = {**before_size, "width": before_size["width"] + 10}
grown = json.loads(json.dumps(planar))
grown["stock"][0]["outline"] = {"Rectangle":after_size}
cases.append(("📏️resize-stock", "ResizeStock", {"id":stock["id"],"expected":before_size,"rectangle":after_size}, planar, grown,
              {**diff(), "stock":{**rows,"modified":[{"id":stock["id"],"patch":{"outline":grown["stock"][0]["outline"]}}]}}))
before_pose = planar["placements"][0]
move = json.loads(json.dumps(planar))
move["placements"][0]["pose"]["x"] += 3
after_pose = move["placements"][0]
key = f'{before_pose["partId"]}#{before_pose["copy"]}'
cases.append(("🧷️change-placement","ChangePlacement",{"expected":before_pose,"replacement":after_pose},planar,move,
              {**diff(),"placements":{**rows,"modified":[{"id":key,"patch":{"pose":after_pose["pose"]}}]}}))
for folder, variant, payload, before, after, change in cases:
    case = fixtures/"🧬️mutations"/folder/"📏️publication"
    items = {
        "🦠️mutation": {variant:payload},
        "🎯️outcome": {"status":"applied"},
        "📸️snapshot/⬅️before": before,
        "📸️snapshot/➡️after": after,
        "🔺️diff": change,
    }
    for path, item in items.items():
        dest = case/path/"🔣️.json"
        assert len(str(dest.resolve())) <= 256, dest
        dest.parent.mkdir(parents=True,exist_ok=True)
        dest.write_text(json.dumps(item,ensure_ascii=False,indent=2)+chr(10))
