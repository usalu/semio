import pathlib
import tempfile
import runpy

from pypdf import PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, NameObject, NumberObject

TICKET = pathlib.Path(__file__).parent
ORACLE = runpy.run_path(str(TICKET / "multiselect-journey-oracle.py"))


def separated(source, output, indices=None):
    writer = PdfWriter(clone_from=source)
    widget_ref = writer.pages[0]["/Annots"][0]
    widget = widget_ref.get_object()
    field = DictionaryObject()
    for key in ("/FT", "/T", "/Ff", "/DA", "/Opt", "/I", "/V"):
        key = NameObject(key)
        if key in widget:
            field[key] = widget.pop(key)
    field[NameObject("/Kids")] = ArrayObject([widget_ref])
    if indices is not None:
        field[NameObject("/I")] = ArrayObject([NumberObject(index) for index in indices])
    owner = writer._add_object(field)
    widget[NameObject("/Parent")] = owner
    writer._root_object["/AcroForm"].get_object()[NameObject("/Fields")] = ArrayObject([owner])
    writer.write(output)


with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated", prefix="mf-") as directory:
    root = pathlib.Path(directory)
    source = root / "combined.pdf"
    split = root / "split.pdf"
    mutated = root / "wrong-index.pdf"
    for indices in ([1], [1, 2], []):
        ORACLE["fixture"](source, indices)
        assert ORACLE["check"](source, indices)["indices"] == indices
        separated(source, split)
        proof = ORACLE["check"](split, indices)
        assert proof["indices"] == proof["rasterSelected"] == indices
    ORACLE["fixture"](source, [1])
    separated(source, mutated, [0])
    try:
        ORACLE["check"](mutated, [1])
    except AssertionError:
        pass
    else:
        raise AssertionError("an incorrect duplicate option was certified")
print("Direct and parent-owned selections agreed in two readers and rendered appearance.")
