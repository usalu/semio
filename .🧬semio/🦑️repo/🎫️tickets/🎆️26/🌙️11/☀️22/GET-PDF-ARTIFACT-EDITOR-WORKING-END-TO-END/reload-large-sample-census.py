"""🧮️ Cross-check decoded sample custody of the three generated large PDF fixtures."""
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import sys
import pymupdf
from pypdf import PdfReader
from pypdf.generic import ContentStream
root = Path(sys.argv[1])
for size, count in (("1200k",6),("3m",15),("8m",41)):
    path = root / ("reload-" + size + ".pdf")
    p = PdfReader(path,strict=True)
    objects = p.pages[0]["/Resources"]["/XObject"]
    decoded, profiles = Counter(), set()
    for operands, opcode in ContentStream(p.pages[0].get_contents(),p).operations:
        if opcode != b"Do": continue
        x = objects[operands[0]]
        assert (x["/Width"], x["/Height"], x["/BitsPerComponent"], x["/Filter"]) == (256,256,8,"/FlateDecode")
        space, ref = x["/ColorSpace"]
        assert space == "/ICCBased" and (ref.get_object()["/N"],ref.get_object()["/Alternate"]) == (3, "/DeviceRGB")
        profiles.add(sha256(ref.get_object().get_data()).hexdigest())
        data = x.get_data()
        assert len(data) == 196608
        decoded[sha256(data).hexdigest()] += 1
    with pymupdf.open(path) as m:
        actual = Counter(sha256(pymupdf.Pixmap(m,obj["xref"]).samples).hexdigest() for obj in m[0].get_image_info(xrefs=True))
        assert actual == decoded and len(m) == len(p.pages) == 1
        assert sum(decoded.values()) == count == len(decoded) and len(profiles) == 1
    print(json.dumps({"fixture":size,"bytes":path.stat().st_size,"fileSha256":sha256(path.read_bytes()).hexdigest(),"drawnSamples":count,"bytesPerSample":196608,"oneRoleBytes":count*196608,"bothRolesBytes":count*196608*2,"profileSha256":next(iter(profiles))}))
