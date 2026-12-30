import json, subprocess, sys, tempfile
from pathlib import Path
import fitz
from pypdf import PdfWriter

root = Path(__file__).parent
generated = root / "🗑️generated"
def call(script, *args):
    result = subprocess.run([sys.executable, "-I", str(root / script), *map(str, args)], capture_output=True, text=True, timeout=60, check=True)
    return json.loads(result.stdout.strip().splitlines()[-1])
with tempfile.TemporaryDirectory(dir=generated, prefix="cli-consistency-") as directory:
    d = Path(directory)
    blank = d / "blank.pdf"
    writer = PdfWriter()
    writer.add_blank_page(612, 792)
    with blank.open("wb") as stream: writer.write(stream)
    assert call("empty-export-oracle.py", blank)["pages"] == 1

    source = d / "layers.pdf"
    call("svg-optional-content-oracle.py", "fixture", source)
    assert len(call("svg-layers-output.py", "source", source)["all"]) == 6
    svg = d / "layers.svg"
    svg.write_text('<svg xmlns="http://www.w3.org/2000/svg"><text>PAGEPUBLIC</text><text>GROUppUBLIC</text><text>FORMPUBLIC</text></svg>')
    assert len(call("svg-layers-output.py", "svg", svg)["visible"]) == 3
    text = d / "layers.txt"
    text.write_text("PAGEPUBLIC GROUppUBLIC FORMPUBLIC PAGEPRIVATE FORMPRIVATE XOBJECTPRIVATE")
    assert len(call("svg-layers-output.py", "text", text)["all"]) == 6

    for script, count in (("svg-whole-oracle.py", 2), ("svg-task-oracle.py", 20)):
        fixture = d / (script + ".pdf")
        assert call(script, "fixture", fixture)["pages"] == count
        height = count * 80 + (count - 1) * 16
        rects = "".join(f'<rect y="{i*96}" width="100" height="80" fill="{"red" if i % 2 == 0 else "blue"}"/>' for i in range(count))
        image = d / (script + ".svg")
        image.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="100" height="{height}" viewBox="0 0 100 {height}">{rects}</svg>')
        assert call(script, "svg", image)["reader"] == "pymupdf"

    shape = d / "shape.pdf"
    assert call("png-transform-oracle.py", "fixture", shape)["pages"] == 1
    assert call("png-transform-oracle.py", "saved", shape, shape)["pixelsEqual"]
    assert call("png-transform-oracle.py", "stable", shape, shape)["metadataEqual"]
    image = d / "shape.png"
    with fitz.open(shape) as doc: doc[0].get_pixmap(matrix=fitz.Matrix(150/72, 150/72), alpha=False).save(image)
    assert call("png-transform-oracle.py", "png", image)["size"] == [417, 334]

    source = d / "form.pdf"
    assert call("form-mcr-scope-fixture.py", source)["pages"] == 2
    saved = d / "form-saved.pdf"
    writer = PdfWriter(clone_from=str(source))
    writer.add_metadata({"/Title": "CLI custody"})
    with saved.open("wb") as stream: writer.write(stream)
    assert call("form-parent-tree-oracle.py", "compare", source, saved, "CLI custody")["title"] == "CLI custody"
print("all six standalone oracle CLI paths passed")
