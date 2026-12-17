#!/usr/bin/env python3
"""🧩 Compose disjoint mounted stages over their exact common closure."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).parent / "🗑️generated"
inputs = {
    "draw-mounted-scene-closure-direct-close-dec12.zip": "3f157240fe4f75ded9d1b8c2c36486e8bd820c18759d737ba3a97c8866fdf483",
    "draw-artboard-framing-hybrid-dec12.zip": "5934f2d6f0b2f7d69907ff2eb5d24b322d04483454c36182bdd1089dceacaff3",
    "draw-raster-graph-reservation-dec12.zip": "323a30700481bc1549206bb67d600a15f8c6b90e3d5399bec63de0356d265509",
    "draw-owned-lane-peer-work-dec12.zip": "d66eecd44354f80a484cb7156f1c4bbb254acc8bec49d7ce9c8e350806495050",
    "draw-owned-lane-peer-work-test-r2-dec12.zip": "f098dcbcf42a3ad89f273d83fa062e5f54850cb61220bf2010883cb93945bd27",
}
archives = {}
for name, digest in inputs.items():
    path = root / name
    assert sha256(path.read_bytes()).hexdigest() == digest
    with ZipFile(path) as archive:
        archives[name] = {item: archive.read(item) for item in archive.namelist()}
base = archives[next(iter(inputs))]
merged = dict(base)
manifest = loads(base["stage.json"])
changed = set()
for name, expected in list(inputs.items())[1:4]:
    data = archives[name]
    assert set(data) == set(base)
    keys = {key for key in base if key.startswith("tree/") and base[key] != data[key]}
    assert len(keys) == (2 if "artboard-framing" in name else 3 if "reservation" in name else 1)
    assert not changed.intersection(keys)
    changed.update(keys)
    source_manifest = loads(data["stage.json"])
    for key in keys:
        merged[key] = data[key]
        path = key.removeprefix("tree/")
        manifest["bases"][path] = source_manifest["bases"][path]
assert len(changed) == 6
lane, = (key for key in changed if "/📦owned-lane/" in key)
test = archives["draw-owned-lane-peer-work-test-r2-dec12.zip"]
production = archives["draw-owned-lane-peer-work-dec12.zip"]
assert {key for key in base if key.startswith("tree/") and test[key] != production[key]} == {lane}
assert test[lane].startswith(production[lane])
for name, body in (("draw-mounted-composite-dec12", merged[lane]), ("draw-mounted-composite-test-dec12", test[lane])):
    output = dict(merged)
    output[lane] = body
    metadata = dict(manifest, id=name, title="Compose Mounted Projection, Reservation and Lane")
    output["stage.json"] = dumps(metadata, ensure_ascii=False).encode()
    target = root / (name + ".zip")
    with ZipFile(target, "x") as archive:
        for path, content in output.items():
            archive.writestr(ZipInfo(path), content, compress_type=ZIP_DEFLATED)
    print(name, sha256(target.read_bytes()).hexdigest())
