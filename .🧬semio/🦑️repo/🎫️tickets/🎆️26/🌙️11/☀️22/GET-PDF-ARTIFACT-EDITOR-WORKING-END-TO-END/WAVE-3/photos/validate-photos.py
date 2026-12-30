"""🔎️ pypdf reads the saved PDFs the Rust laws write (SEMIO_PDF_PHOTO_OUTPUT): every JPEG is one DCTDecode stream equal to
the input file, and each PNG plane decodes to the samples of the input. python validate-photos.py <directory>"""
import pathlib, sys, zlib
from pypdf import PdfReader
from pypdf.generic import IndirectObject

def images(path):
    reader = PdfReader(str(path))
    for number in range(1, reader.trailer["/Size"]):
        value = reader.get_object(IndirectObject(number, 0, reader))
        if hasattr(value, "get") and value.get("/Subtype") == "/Image":
            yield value

def unfiltered(data, width, colors):
    row, out, prior = width * colors, bytearray(), bytearray(width * colors)
    for start in range(0, len(data), row + 1):
        tag, line = data[start], bytearray(data[start + 1:start + 1 + row])
        for at in range(row):
            left = line[at - colors] if at >= colors else 0
            corner = prior[at - colors] if at >= colors else 0
            up = prior[at]
            guess = left + up - corner
            paeth = min((left, up, corner), key=lambda value: abs(guess - value))
            line[at] = (line[at] + (0, left, up, (left + up) // 2, paeth)[tag]) & 255
        out += line
        prior = line
    return bytes(out)

def png_samples(path):
    data, at, idat = path.read_bytes(), 8, b""
    while at < len(data):
        length, kind = int.from_bytes(data[at:at + 4], "big"), data[at + 4:at + 8]
        if kind == b"IHDR":
            width, height, depth, color = int.from_bytes(data[at + 8:at + 12], "big"), int.from_bytes(data[at + 12:at + 16], "big"), data[at + 16], data[at + 17]
        if kind == b"IDAT":
            idat += data[at + 8:at + 8 + length]
        at += length + 12
    assert depth == 8 and color in (2, 6)
    channels = 3 if color == 2 else 4
    return width, height, channels, unfiltered(zlib.decompress(idat), width, channels)

directory = pathlib.Path(sys.argv[1])
checked = 0
for pdf in directory.glob("*.pdf"):
    streams = list(images(pdf))
    for photo in sorted(directory.glob(f"{pdf.stem}.*.jpg")):
        found = [s for s in streams if s["/Filter"] in ("/DCTDecode", ["/DCTDecode"]) and s._data == photo.read_bytes()]
        assert len(found) == 1, f"{photo.name}: {len(found)} DCT streams equal the file"
        checked += 1
    source = directory / f"{pdf.stem}.png"
    if source.exists():
        width, height, channels, samples = png_samples(source)
        planes = {3: bytes(b for at, b in enumerate(samples) if at % channels < 3)}
        if channels == 4:
            planes[1] = samples[3::4]
        for colors, expected in planes.items():
            space = "/DeviceRGB" if colors == 3 else "/DeviceGray"
            found = [s for s in streams if s["/ColorSpace"] == space and int(s["/Width"]) == width]
            assert any(s.get_data() == expected for s in found), f"{pdf.name}: no {space} plane equals the PNG"
            checked += 1
assert checked, "nothing to check"
print(f"pypdf: {checked} image streams equal their input files")
