"""Writes the optimisation fixtures: one bloated document with everything that must survive, a signed variant and an AES-256 protected one (PyMuPDF)."""
import pathlib
import sys

HERE = pathlib.Path(__file__).parent


def stream(entries, data):
    return b"<<" + entries + b" /Length %d>>\nstream\n" % len(data) + data + b"\nendstream"


def document(signed):
    pixels = bytes((x * 8 ^ y * 8) & 255 for y in range(32) for x in range(32) for _ in range(3))
    image = stream(b"/Type /XObject /Subtype /Image /Width 32 /Height 32 /ColorSpace /DeviceRGB /BitsPerComponent 8", pixels)
    stamp = stream(b"/Type /XObject /Subtype /Form /BBox [0 0 100 20] /Resources <</Font <</F1 7 0 R>>>>", b"BT /F1 12 Tf 2 5 Td (Shared stamp) Tj ET\n" * 1)

    def content(number):
        lines = b"".join(b"BT /F1 12 Tf 40 %d Td (Page %d line %02d of the optimisation fixture) Tj ET\n" % (700 - row * 14, number, row) for row in range(30))
        return stream(b"", lines + b"q 64 0 0 64 40 150 cm /Im0 Do Q\nq 1 0 0 1 200 150 cm /Fm0 Do Q\n")

    appearance = stream(b"/Type /XObject /Subtype /Form /BBox [0 0 160 20] /Resources <</Font <</F1 7 0 R>>>>", b"/Tx BMC BT /F1 10 Tf 2 6 Td (Ada Lovelace) Tj ET EMC\n")
    attachment = b"name;value\n" + b"semio;optimise\n" * 200
    objects = {
        1: b"<</Type /Catalog /Pages 2 0 R /Outlines 14 0 R /AcroForm 17 0 R /Names <</EmbeddedFiles <</Names [(data.csv) 19 0 R]>>>>>>",
        2: b"<</Type /Pages /Kids [3 0 R 4 0 R] /Count 2>>",
        3: b"<</Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 5 0 R /Resources <</Font <</F1 7 0 R>> /XObject <</Im0 8 0 R /Fm0 10 0 R>>>> /Annots [12 0 R 13 0 R 18 0 R]>>",
        4: b"<</Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 6 0 R /Resources <</Font <</F1 7 0 R>> /XObject <</Im0 9 0 R /Fm0 11 0 R>>>>>>",
        5: content(1),
        6: content(2),
        7: b"<</Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding>>",
        8: image,
        9: image,
        10: stamp,
        11: stamp,
        12: b"<</Type /Annot /Subtype /Link /Rect [40 740 240 756] /Border [0 0 0] /A <</S /URI /URI (https://example.org/optimise)>>>>",
        13: b"<</Type /Annot /Subtype /Link /Rect [40 720 240 736] /Border [0 0 0] /Dest [4 0 R /Fit]>>",
        14: b"<</Type /Outlines /First 15 0 R /Last 16 0 R /Count 2>>",
        15: b"<</Title (First page) /Parent 14 0 R /Next 16 0 R /Dest [3 0 R /Fit]>>",
        16: b"<</Title (Second page) /Parent 14 0 R /Prev 15 0 R /Dest [4 0 R /Fit]>>",
        17: b"<</Fields [18 0 R%s] /DR <</Font <</F1 7 0 R>>>> /DA (/F1 10 Tf 0 g)%s>>" % ((b" 23 0 R", b" /SigFlags 3") if signed else (b"", b"")),
        18: b"<</Type /Annot /Subtype /Widget /FT /Tx /T (name) /V (Ada Lovelace) /Rect [40 100 200 120] /P 3 0 R /F 4 /AP <</N 21 0 R>>>>",
        19: b"<</Type /Filespec /F (data.csv) /UF (data.csv) /EF <</F 20 0 R>>>>",
        20: stream(b"/Type /EmbeddedFile /Params <</Size %d>>" % len(attachment), attachment),
        21: appearance,
        22: stream(b"", b"unreachable " * 2000),
    }
    if signed:
        objects[23] = b"<</FT /Sig /T (seal) /V 24 0 R>>"
        objects[24] = b"<</Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached /ByteRange [0 10 20 10] /Contents <00112233>>>"
    out = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
    offsets = {}
    for number in sorted(objects):
        offsets[number] = len(out)
        out += b"%d 0 obj\n" % number + objects[number] + b"\nendobj\n"
    size = max(objects) + 1
    start = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % size
    for number in range(1, size):
        out += b"%010d 00000 n \n" % offsets[number] if number in offsets else b"0000000000 00000 f \n"
    out += b"trailer\n<</Size %d /Root 1 0 R /ID [<00112233445566778899aabbccddeeff> <00112233445566778899aabbccddeeff>]>>\nstartxref\n%d\n%%%%EOF\n" % (size, start)
    return bytes(out)


if __name__ == "__main__":
    target = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    (target / "📄️bloated.pdf").write_bytes(document(False))
    (target / "🔏️signed.pdf").write_bytes(document(True))
    import pymupdf

    plain = pymupdf.open(stream=document(False), filetype="pdf")
    plain.save(target / "🔐️protected.pdf", encryption=pymupdf.PDF_ENCRYPT_AES_256, user_pw="semio", owner_pw="semio-owner", no_new_id=True)
