import json
from pathlib import Path
import sys

from PIL import Image, ImageChops

same_dimension = "--2d-kinds" in sys.argv[1:]
directories = [Path(argument) for argument in sys.argv[1:] if argument != "--2d-kinds"]
assert len(directories) == 2
dimensions = set()
receipts = set()
kinds = set()
for directory in directories:
    report = json.loads((directory / "report.json").read_text(encoding="utf-8"))
    assert report["pass"] and report["caseId"]
    dimensions.add(report["dimension"])
    receipts.add(report["wasmSha256"])
    kinds.add(report["kind"])
    frames = {}
    for step in ("baseline", "heated", "undo", "redo"):
        with Image.open(directory / (step + ".png")) as image:
            frames[step] = image.convert("RGB")
    assert len({frame.size for frame in frames.values()}) == 1
    assert ImageChops.difference(frames["baseline"], frames["undo"]).getbbox() is None
    assert ImageChops.difference(frames["heated"], frames["redo"]).getbbox() is None
    difference = ImageChops.difference(frames["baseline"], frames["heated"])
    width, height = difference.size
    interior = difference.crop((0, height // 10, width, height - height // 10))
    red, green, blue = interior.split()
    mask = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    pixels = mask.width * mask.height - mask.histogram()[0]
    assert pixels >= 16, (report["dimension"], pixels)
    print(f'{report["dimension"]} Results viewport changed in {pixels} interior pixels and replayed both frames exactly')

assert len(receipts) == 1
assert (dimensions == {"2d"} and kinds == {"continuum", "member"}) if same_dimension else (dimensions == {"2d", "3d"} and len(kinds) == 1)
