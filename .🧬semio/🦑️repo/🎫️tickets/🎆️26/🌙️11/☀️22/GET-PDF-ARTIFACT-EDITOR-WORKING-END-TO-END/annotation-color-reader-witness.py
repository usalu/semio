from pathlib import Path
import json
import fitz
from pypdf import PdfWriter, PdfReader
from pypdf.generic import ArrayObject, DictionaryObject, FloatObject, NameObject, NumberObject

root = Path(__file__).parent / "🗑️generated" / "annotation-color-witness"
root.mkdir(parents=True, exist_ok=True)
source = root / "colors.pdf"
writer = PdfWriter()
page = writer.add_blank_page(width=400, height=160)
colors = [[0.5], [0.2,0.4,0.6], [0.1,0.2,0.3,0.4], []]
annots = ArrayObject()
for i, color in enumerate(colors):
    x = 20 + i*90
    annot = DictionaryObject({NameObject("/Type"):NameObject("/Annot"),NameObject("/Subtype"):NameObject("/Square"),NameObject("/Rect"):ArrayObject([NumberObject(x),NumberObject(50),NumberObject(x+60),NumberObject(110)]),NameObject("/Border"):ArrayObject([NumberObject(0),NumberObject(0),NumberObject(6)]),NameObject("/C"):ArrayObject([FloatObject(v) for v in color])})
    annots.append(writer._add_object(annot))
page[NameObject("/Annots")] = annots
with source.open("wb") as f: writer.write(f)
r = PdfReader(source)
read = [[float(v) for v in item.get_object()["/C"]] for item in r.pages[0]["/Annots"]]
assert read == colors, read
doc = fitz.open(source)
ann = list(doc[0].annots())
seen = [a.colors["stroke"] for a in ann]
pix = doc[0].get_pixmap(alpha=False, annots=True)
def sample(x,y):
    at = (y*pix.width+x)*pix.n
    return list(pix.samples[at:at+3])
print(json.dumps({"stored":read,"fitz_stroke":seen,"border_samples":[sample(50+90*i,52) for i in range(4)]}))

for name, color in [("expected-gray-edit", [0.5,0.5,0.5]), ("current-projection", [0.5,0.5,0.0])]:
    edited = PdfWriter(clone_from=str(source))
    edited.pages[0]["/Annots"][0].get_object()[NameObject("/C")] = ArrayObject([FloatObject(v) for v in color])
    target = root / (name + ".pdf")
    with target.open("wb") as f: edited.write(f)
    actual = [float(v) for v in PdfReader(target).pages[0]["/Annots"][0].get_object()["/C"]]
    assert actual == color
    out = fitz.open(target)
    image = out[0].get_pixmap(alpha=False, annots=True)
    pos = (52*image.width+50)*image.n
    pixel = list(image.samples[pos:pos+3])
    assert pixel == ([127,127,127] if name == "expected-gray-edit" else [127,127,0]), pixel
    print(json.dumps({"case":name,"stored":actual,"border_pixel":pixel}))
