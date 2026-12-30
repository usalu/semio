import io, json, struct, sys, zlib
from pathlib import Path
import fitz
from pypdf import PdfReader, PdfWriter

RGB = bytes([v for y in range(8) for x in range(8) for v in ((230 if x < 4 else 20), (30 if y < 4 else 210), (60 if (x+y)%2 else 180))])
def chunk(kind, data):
    body = kind + data
    return struct.pack('>I', len(data)) + body + struct.pack('>I', zlib.crc32(body) & 0xffffffff)
def png():
    rows = b''.join(b'\0' + RGB[y*24:(y+1)*24] for y in range(8))
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB',8,8,8,2,0,0,0)) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b'')
def create(folder):
    folder.mkdir(parents=True, exist_ok=True)
    w = PdfWriter(); w.add_blank_page(width=612, height=792)
    with (folder/'input.pdf').open('wb') as f: w.write(f)
    (folder/'witness.png').write_bytes(png())
def check(path):
    reader = PdfReader(path)
    assert len(reader.pages) == 1
    page = reader.pages[0]
    resources = page.get('/Resources', {})
    objects = resources.get('/XObject')
    images = [] if objects is None else [o.get_object() for o in objects.get_object().values() if o.get_object().get('/Subtype') == '/Image']
    assert len(images) == 1, len(images)
    image = images[0]
    assert (int(image['/Width']),int(image['/Height'])) == (8,8)
    assert image.get_data() == RGB, 'pypdf decoded RGB mismatch'
    doc = fitz.open(path); page2 = doc[0]
    imgs = page2.get_images(full=True)
    assert len(imgs) == 1
    pix = fitz.Pixmap(doc, imgs[0][0])
    assert pix.n == 3 and pix.samples == RGB, 'PyMuPDF decoded RGB mismatch'
    rects = page2.get_image_rects(imgs[0][0]); assert len(rects) == 1
    r = rects[0]; center = ((r.x0+r.x1)/2,(r.y0+r.y1)/2)
    assert abs(center[0]-306) < 4 and abs(center[1]-396) < 4, (center, list(r))
    print(json.dumps({'pypdf':'pass','pymupdf':'pass','image':[8,8], 'center':center, 'rect':list(r)}))
mode, path = sys.argv[1:3]
if mode == 'create': create(Path(path))
elif mode == 'check': check(path)
elif mode == 'control':
    folder = Path(path); create(folder)
    try: check(folder/'input.pdf')
    except (AssertionError, KeyError): pass
    else: raise AssertionError('missing image accepted')
    doc = fitz.open(folder/'input.pdf'); doc[0].insert_image(fitz.Rect(302,392,310,400),stream=png()); doc.save(folder/'control.pdf'); doc.close()
    check(folder/'control.pdf')
    doc = fitz.open(folder/'input.pdf'); doc[0].insert_image(fitz.Rect(102,192,110,200),stream=png()); doc.save(folder/'wrong-location.pdf'); doc.close()
    try: check(folder/'wrong-location.pdf')
    except AssertionError: pass
    else: raise AssertionError('wrong location accepted')
else: raise ValueError(mode)
