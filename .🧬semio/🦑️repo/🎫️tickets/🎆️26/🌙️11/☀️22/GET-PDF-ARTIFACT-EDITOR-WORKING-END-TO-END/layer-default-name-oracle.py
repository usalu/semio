import io
import pymupdf
from pypdf import PdfReader

def archive(name, visible):
    with pymupdf.open() as document:
        document.new_page()
        identity = document.add_ocg(name, on=visible)
        return document.tobytes(), identity

def inspect(data, identity, name, visible):
    with pymupdf.open(stream=data, filetype="pdf") as document:
        layer = document.get_ocgs()[identity]
        assert layer["name"] == name
        assert layer["on"] is visible
    properties = PdfReader(io.BytesIO(data)).trailer["/Root"]["/OCProperties"]
    [reference] = properties["/OCGs"]
    assert reference.idnum == identity
    assert reference.get_object()["/Name"] == name
    setting = "/ON" if visible else "/OFF"
    assert [row.idnum for row in properties["/D"][setting]] == [identity]

for name in ("Layer", "é" * 300 + " tail", "😀" * 129 + " tail"):
    original, identity = archive(name, True)
    inspect(original, identity, name, True)
    with pymupdf.open(stream=original, filetype="pdf") as document:
        document.set_layer(-1, on=[], off=[identity])
        changed = document.tobytes()
    inspect(changed, identity, name, False)
print("3 visibility transitions preserved exact optional-content names in both readers")
