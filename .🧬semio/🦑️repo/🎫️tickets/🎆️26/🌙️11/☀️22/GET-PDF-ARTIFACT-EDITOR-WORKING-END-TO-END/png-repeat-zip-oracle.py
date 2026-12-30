import hashlib, json, sys, zipfile
from pathlib import Path
import pymupdf

def check(path):
    expected = ['page-2.png', 'page-1.png', 'page-2-2.png']
    with zipfile.ZipFile(path) as z:
        items = z.infolist()
        names = [x.filename for x in items]
        assert len(names) == len(set(names)) and names == expected, names
        pixels = []
        for item in items:
            data = z.read(item)
            image = pymupdf.Pixmap(data)
            assert image.width > 0 and image.height > 0
            pixels.append((image.width, image.height, hashlib.sha256(image.samples).hexdigest()))
        assert pixels[0] == pixels[2] and pixels[0] != pixels[1], pixels
    return {'entries': names, 'pixels': pixels, 'bytes':path.stat().st_size, 'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}

def fixture(path):
    doc = pymupdf.open()
    for colour in ((1,0,0),(0,0,1)):
        page = doc.new_page(width=200,height=200)
        page.draw_rect(pymupdf.Rect(20,30,160,150),color=colour,fill=colour)
    doc.save(path)
    return {'pages':len(doc), 'bytes':path.stat().st_size, 'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}

if __name__ == '__main__': print(json.dumps((fixture if sys.argv[1] == 'fixture' else check)(Path(sys.argv[2]))))
