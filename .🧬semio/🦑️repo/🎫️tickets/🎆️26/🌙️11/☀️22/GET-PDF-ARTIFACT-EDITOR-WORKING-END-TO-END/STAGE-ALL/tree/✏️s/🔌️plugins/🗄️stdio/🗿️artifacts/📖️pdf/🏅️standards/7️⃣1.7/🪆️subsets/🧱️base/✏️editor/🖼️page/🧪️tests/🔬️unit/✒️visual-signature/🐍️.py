"""🔮️ Checks the expected values of the visual signature fixture with pypdf's own affine transformation and annotation reader."""

import io
import json
import pathlib
import sys

from pypdf import PdfReader, PdfWriter, Transformation
from pypdf.generic import ArrayObject, DictionaryObject, FloatObject, NameObject

fixture = json.loads((pathlib.Path(__file__).resolve().parent.parent / "🧪️visual-signature.json").read_text(encoding="utf-8"))


def pairs(flat):
    return [(flat[index], flat[index + 1]) for index in range(0, len(flat), 2)]


def close(left, right):
    return len(left) == len(right) and all(abs(a - b) < 1e-6 for a, b in zip(left, right))


for case in fixture["reshape"]:
    old, new = case["rect"], case["to"]
    moved = Transformation().translate(-old[0], -old[1]).scale((new[2] - new[0]) / (old[2] - old[0]), (new[3] - new[1]) / (old[3] - old[1])).translate(new[0], new[1])
    got = [value for pair in pairs(case["points"]) for value in moved.apply_on(pair)]
    assert close(got, case["expected"]), (case["name"], got)

for case in fixture["drawn"]:
    writer = PdfWriter()
    page = writer.add_blank_page(200, 300)
    page[NameObject("/Annots")] = ArrayObject()
    for signature in case["signatures"]:
        points = [value for path in signature["paths"] for value in path]
        box = [min(points[0::2]) - 1, min(points[1::2]) - 1, max(points[0::2]) + 1, max(points[1::2]) + 1]
        assert close(box, signature["rect"]), (case["name"], box)
        page[NameObject("/Annots")].append(writer._add_object(DictionaryObject({
            NameObject("/Type"): NameObject("/Annot"),
            NameObject("/Subtype"): NameObject("/Ink"),
            NameObject("/Rect"): ArrayObject(map(FloatObject, box)),
            NameObject("/InkList"): ArrayObject(ArrayObject(map(FloatObject, path)) for path in signature["paths"]),
        })))
    output = io.BytesIO()
    writer.write(output)
    read = [annotation.get_object() for annotation in PdfReader(output).pages[0]["/Annots"]]
    assert [[[float(value) for value in path] for path in annotation["/InkList"]] for annotation in read] == [signature["paths"] for signature in case["signatures"]], case["name"]

sys.stdout.write(f"ok {len(fixture['reshape'])} reshape {len(fixture['drawn'])} drawn\n")
