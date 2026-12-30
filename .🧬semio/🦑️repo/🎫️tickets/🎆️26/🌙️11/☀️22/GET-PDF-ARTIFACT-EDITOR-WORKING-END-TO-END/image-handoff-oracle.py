import json, pathlib, sys
import pymupdf
from pypdf import PdfReader

here = pathlib.Path(__file__).parent
v = json.loads((here / 'image-handoff-vectors.json').read_text())
out = here / '🗑️generated' / 'image-handoff-oracle'
out.mkdir(parents=True, exist_ok=True)
raw = bytes.fromhex(v['rawHex']); invalid = bytes.fromhex(v['invalidHex'])
assert len(raw) == v['expectedBytes'] and len(invalid) == v['expectedBytes']-1
pix = pymupdf.Pixmap(pymupdf.csRGB,v['width'],v['height'],raw,False)
try:
    pymupdf.Pixmap(pymupdf.csRGB,v['width'],v['height'],invalid,False)
    raise AssertionError('short sample was accepted')
except ValueError:
    pass
jpeg = pix.tobytes('jpg')
doc = pymupdf.open(); page = doc.new_page(width=100,height=100)
page.insert_image(pymupdf.Rect(0,0,40,40),pixmap=pix)
page.insert_image(pymupdf.Rect(50,0,90,40),stream=jpeg)
file = out / 'both.pdf'; doc.save(file,deflate=True);doc.close()
reader=PdfReader(str(file),strict=True)
images=[obj.get_object() for obj in reader.pages[0]['/Resources']['/XObject'].values()]
by_filter={str(obj.get('/Filter')):obj for obj in images}
assert set(by_filter)=={'/FlateDecode','/DCTDecode'},list(by_filter)
assert by_filter['/FlateDecode'].get_data()==raw
assert by_filter['/DCTDecode'].get_data()==jpeg
for image in images: assert int(image['/Width'])==v['width'] and int(image['/Height'])==v['height']
visual=pymupdf.open(file); assert len(visual[0].get_images(full=True))==2 and len(visual[0].get_pixmap().samples)>0
print('PyMuPDF rejects short samples; pypdf verifies Flate bytes, JPEG bytes, and dimensions')
