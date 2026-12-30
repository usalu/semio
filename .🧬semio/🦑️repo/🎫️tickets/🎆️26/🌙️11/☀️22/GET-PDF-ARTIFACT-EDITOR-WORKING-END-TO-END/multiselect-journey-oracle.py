import hashlib,json,pathlib,re,sys
import pymupdf
from pypdf import PdfWriter,PdfReader
from pypdf.generic import ArrayObject,DecodedStreamObject,DictionaryObject,NameObject,NumberObject,RectangleObject,TextStringObject
def n(s): return NameObject('/'+s)
def fixture(path,indices=()):
 w=PdfWriter();page=w.add_blank_page(200,150);font=w._add_object(DictionaryObject({n('Type'):n('Font'),n('Subtype'):n('Type1'),n('BaseFont'):n('Helvetica')}));ap=DecodedStreamObject();ap.update({n('Type'):n('XObject'),n('Subtype'):n('Form'),n('BBox'):RectangleObject([0,0,160,100]),n('Resources'):DictionaryObject({n('Font'):DictionaryObject({n('Helv'):font})})});ap.set_data(b'1 1 1 rg 0 0 160 100 re f '+b''.join(f'0.6 0.75 0.95 rg 1 {85-i*13.8} 158 13.8 re f '.encode() for i in indices)+b'0 0 0 rg BT /Helv 12 Tf 5 80 Td (First) Tj 0 -25 Td (Second) Tj 0 -25 Td (Third) Tj ET');apr=w._add_object(ap)
 field=DictionaryObject({n('Type'):n('Annot'),n('Subtype'):n('Widget'),n('FT'):n('Ch'),n('T'):TextStringObject('duplicates'),n('Ff'):NumberObject(1<<21),n('Rect'):RectangleObject([20,20,180,120]),n('DA'):TextStringObject('/Helv 12 Tf 0 g'),n('Opt'):ArrayObject([ArrayObject([TextStringObject(a),TextStringObject(b)]) for a,b in [('same','First'),('same','Second'),('other','Third')]]),n('AP'):DictionaryObject({n('N'):apr})});
 if indices:
  field[n('V')]=ArrayObject([TextStringObject(['same','same','other'][i]) for i in indices]);field[n('I')]=ArrayObject([NumberObject(i) for i in indices])
 ref=w._add_object(field);page[n('Annots')]=ArrayObject([ref]);w._root_object[n('AcroForm')]=w._add_object(DictionaryObject({n('Fields'):ArrayObject([ref]),n('DR'):DictionaryObject({n('Font'):DictionaryObject({n('Helv'):font})}),n('DA'):TextStringObject('/Helv 12 Tf 0 g')}));w.write(path)
def check(path, indices):
    reader = PdfReader(path, strict=True)
    field = reader.get_fields()["duplicates"]
    value = field.get("/V")
    values = [] if value is None else list(map(str, value)) if isinstance(value, ArrayObject) else [str(value)]
    wanted = [["same", "same", "other"][index] for index in indices]
    assert values == wanted, (values, wanted)

    [field_ref] = reader.trailer["/Root"]["/AcroForm"]["/Fields"]
    [widget_ref] = reader.pages[0]["/Annots"]
    raw = field_ref.get_object()
    widget = widget_ref.get_object()
    assert widget["/Subtype"] == "/Widget" and "/N" in widget["/AP"]
    owner_ref = widget.raw_get("/Parent") if "/Parent" in widget else widget_ref
    assert (owner_ref.idnum, owner_ref.generation) == (field_ref.idnum, field_ref.generation)
    actual = [int(index) for index in raw.get("/I", [])]
    assert actual == indices, (actual, indices)

    with pymupdf.open(path) as doc:
        [widget] = doc[0].widgets()
        assert widget.field_name == "duplicates" and widget.xref == widget_ref.idnum
        parent_kind, parent = doc.xref_get_key(widget.xref, "Parent")
        owner = widget.xref
        if parent_kind != "null":
            assert parent_kind == "xref"
            owner_text, generation, marker = parent.split()
            assert marker == "R" and int(generation) == field_ref.generation
            owner = int(owner_text)
        assert owner == field_ref.idnum and doc.xref_get_key(owner, "T") == ("string", "duplicates")
        kind, wire = doc.xref_get_key(owner, "I")
        assert (kind == "null" and not indices) or (kind == "array" and [int(index) for index in wire.strip("[]").split()] == indices)
        kind, wire = doc.xref_get_key(owner, "V")
        if kind == "array":
            assert re.fullmatch(r"\[(?:\s*\((?:same|other)\))*\s*\]", wire)
            mupdf_values = re.findall(r"\((same|other)\)", wire)
        else:
            assert kind in ("null", "string")
            mupdf_values = [] if kind == "null" else [wire]
        assert mupdf_values == wanted
        pixels = doc[0].get_pixmap(alpha=False)
        assert any(sample < 180 for sample in pixels.samples)
        highlighted = []
        for index, y in enumerate((37, 51, 65)):
            offset = y * pixels.stride + 170 * pixels.n
            red, green, blue = pixels.samples[offset:offset + 3]
            if blue > red + 15 and blue > green + 5:
                highlighted.append(index)
        assert highlighted == indices, (highlighted, indices)
    data = path.read_bytes()
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "indices": indices, "values": values,
            "readers": ["pypdf", "pymupdf"], "rasterSelected": highlighted}

if __name__=='__main__':
 mode,path,selection=sys.argv[1:];path=pathlib.Path(path);indices=[] if selection=='empty' else [int(x) for x in selection.split(',')];
 if mode=='fixture': fixture(path,indices)
 print(json.dumps(check(path,indices)))
