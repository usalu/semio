from pathlib import Path
from hashlib import sha256
import json
import sys
import fitz
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, BooleanObject, DecodedStreamObject, DictionaryObject, NameObject, NullObject, NumberObject, TextStringObject

def name(value):
    return NameObject("/" + value)

def dictionary(**values):
    return DictionaryObject({name(key): value for key, value in values.items()})

def number(value):
    return NumberObject(value)

def stream(writer, data, **entries):
    value = DecodedStreamObject()
    value.set_data(data)
    value.update(dictionary(**entries))
    return writer._add_object(value)

def image(writer, rgb):
    return stream(writer, bytes(rgb), Type=name("XObject"), Subtype=name("Image"),
                  Width=number(1), Height=number(1), ColorSpace=name("DeviceRGB"), BitsPerComponent=number(8))

def marks(items):
    return ArrayObject([NullObject() if item is None else item for item in items])

writer = PdfWriter()
first = writer.add_blank_page(150, 100)
second = writer.add_blank_page(150, 100)
red = image(writer, (240, 20, 20))
blue = image(writer, (30, 40, 240))
green = image(writer, (20, 230, 40))
form = stream(writer, b"/Figure << /MCID 5 >> BDC q 30 0 0 30 0 0 cm /Blue Do Q EMC",
              Type=name("XObject"), Subtype=name("Form"), BBox=ArrayObject([number(n) for n in (0,0,30,30)]),
              Resources=dictionary(XObject=dictionary(Blue=blue)), StructParents=number(2))
first.update(dictionary(Resources=dictionary(XObject=dictionary(PageRed=red, Reusable=form)),
                        StructParents=number(0),
                        Contents=stream(writer, b"/Figure << /MCID 5 >> BDC q 30 0 0 30 10 20 cm /PageRed Do Q EMC q 1 0 0 1 65 20 cm /Reusable Do Q q 1 0 0 1 105 20 cm /Reusable Do Q")))
second.update(dictionary(Resources=dictionary(XObject=dictionary(PageGreen=green)),
                         StructParents=number(1),
                         Contents=stream(writer, b"/Figure << /MCID 7 >> BDC q 30 0 0 30 10 20 cm /PageGreen Do Q EMC")))
tree = DictionaryObject()
root = writer._add_object(tree)
figure = writer._add_object(dictionary(Type=name("StructElem"), S=name("Figure"), P=root, Pg=first.indirect_reference,
                                    Alt=TextStringObject("Reusable blue and next-page green"),
                                    K=ArrayObject([
                                        dictionary(Type=name("MCR"), Pg=first.indirect_reference, Stm=form, MCID=number(5)),
                                        dictionary(Type=name("MCR"), Pg=second.indirect_reference, MCID=number(7)),
                                    ])))
tree.update(dictionary(Type=name("StructTreeRoot"), K=figure, ParentTree=dictionary(Nums=ArrayObject([
    number(0), marks([None]*6), number(1), marks([None]*7+[figure]), number(2), marks([None]*5+[figure]),
])), ParentTreeNextKey=number(3)))
writer.root_object.update(dictionary(StructTreeRoot=root, Lang=TextStringObject("en-GB")))
writer.root_object[name("MarkInfo")] = dictionary(Marked=BooleanObject(True))
writer.add_metadata({"/Title":"Marked image scope fixture"})
target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "🗑️generated" / "form-mcr-scope.pdf"
with target.open("wb") as file:
    writer.write(file)
reader = PdfReader(target, strict=True)
first, second = reader.pages
mcr = reader.root_object["/StructTreeRoot"]["/K"]["/K"]
assert mcr[0].raw_get("/Pg") == first.indirect_reference and mcr[0]["/MCID"] == 5
assert mcr[0].raw_get("/Stm") == first["/Resources"]["/XObject"].raw_get("/Reusable")
assert mcr[1].raw_get("/Pg") == second.indirect_reference and mcr[1]["/MCID"] == 7 and "/Stm" not in mcr[1]
def image_operators(page):
    return [operands[0] for operands, opcode in page.get_contents().operations if opcode == b"Do"]
assert image_operators(first) == ["/PageRed","/Reusable","/Reusable"]
assert image_operators(second) == ["/PageGreen"]
with fitz.open(target) as doc:
    page = doc[0].get_pixmap(alpha=False)
    assert page.pixel(20,65)[:3] == (240,20,20)
    assert page.pixel(75,65)[:3] == page.pixel(115,65)[:3] == (30,40,240)
    assert doc[1].get_pixmap(alpha=False).pixel(20,65)[:3] == (20,230,40)
print("pypdf confirmed page and Form scopes; MuPDF confirmed four image placements")
print(json.dumps({"sha256": sha256(target.read_bytes()).hexdigest(), "pages": 2, "images": 4,
                  "formMark": [0, 5], "pageMark": [1, 7], "readers": ["pypdf", "pymupdf"]}))
