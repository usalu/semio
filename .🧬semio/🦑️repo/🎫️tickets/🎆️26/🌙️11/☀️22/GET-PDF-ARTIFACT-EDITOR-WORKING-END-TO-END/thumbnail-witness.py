import hashlib
import json
import sys
from pathlib import Path

import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import DecodedStreamObject, NameObject

STREAMS = [b"1 0 0 rg 20 120 60 50 re f\n", b"0 0 1 rg 120 20 60 50 re f\n", b""]


def fixture(path):
    writer = PdfWriter()
    for data in STREAMS:
        page = writer.add_blank_page(width=200, height=200)
        stream = DecodedStreamObject()
        stream.set_data(data)
        page[NameObject('/Contents')] = writer._add_object(stream)
    with open(path, 'wb') as output:
        writer.write(output)


def witness(path):
    reader = PdfReader(path, strict=True)
    assert len(reader.pages) == 3
    operations = []
    for page in reader.pages:
        assert list(page.mediabox) == [0, 0, 200, 200]
        ops = page.get_contents().operations
        operations.append([(str(op, 'ascii'), [float(x) for x in args]) for args, op in ops])
    assert operations == [
        [('rg', [1, 0, 0]), ('re', [20, 120, 60, 50]), ('f', [])],
        [('rg', [0, 0, 1]), ('re', [120, 20, 60, 50]), ('f', [])], []]
    document = pymupdf.open(path)
    pages = []
    for page in document:
        pix = page.get_pixmap(matrix=pymupdf.Matrix(1, 1), alpha=False, colorspace=pymupdf.csRGB)
        points = []
        for y in range(pix.height):
            for x in range(pix.width):
                i = (y * pix.width + x) * 3
                r, g, b = pix.samples[i:i + 3]
                if max(r, g, b) - min(r, g, b) > 100 and max(r, g, b) > 180 and min(r, g, b) < 80:
                    points.append((x, y, 'red' if r > b else 'blue'))
        if points:
            xs, ys, colors = zip(*points)
            assert len(set(colors)) == 1
            pages.append({'color': colors[0], 'bounds': [min(xs)/pix.width, min(ys)/pix.height, (max(xs)+1)/pix.width, (max(ys)+1)/pix.height], 'occupancy': len(points)/(pix.width*pix.height)})
        else:
            pages.append({'color': None, 'bounds': None, 'occupancy': 0})
    assert pages == [
        {'color': 'red', 'bounds': [0.1, 0.15, 0.4, 0.4], 'occupancy': 0.075},
        {'color': 'blue', 'bounds': [0.6, 0.65, 0.9, 0.9], 'occupancy': 0.075},
        {'color': None, 'bounds': None, 'occupancy': 0}]
    return {'sha256': hashlib.sha256(Path(path).read_bytes()).hexdigest(), 'pages': pages, 'operators': operations, 'raster': 'MuPDF RGB 200x200, top-left origin'}


if __name__ == '__main__':
    mode, path = sys.argv[1:]
    if mode == 'fixture':
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        fixture(path)
    elif mode != 'check':
        raise ValueError(mode)
    print(json.dumps(witness(path)))
