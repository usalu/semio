import json, pathlib, subprocess, sys
from PIL import Image
Image.MAX_IMAGE_PIXELS = None
fixture = json.loads(pathlib.Path(sys.argv[1]).read_text())
for case in fixture["jbig2"]:
    if "black" not in case: continue
    w, h, data = case["width"], case["height"], bytes.fromhex(case["dataHex"])
    pw, ph = (w, h) if w <= 100 else (w // 10, h // 10)
    content = f"q {pw} 0 0 {ph} 0 0 cm /Im Do Q".encode()
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw} {ph}] /Contents 4 0 R /Resources << /XObject << /Im 5 0 R >> >> >>".encode(),
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content),
        b"<< /Type /XObject /Subtype /Image /Width %d /Height %d /ColorSpace /DeviceGray /BitsPerComponent 1 /Filter /JBIG2Decode /Length %d >>\nstream\n%s\nendstream" % (w, h, len(data), data)]
    out, offsets = b"%PDF-1.7\n", []
    for i, o in enumerate(objects, 1):
        offsets.append(len(out)); out += b"%d 0 obj\n%s\nendobj\n" % (i, o)
    x = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offsets)
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objects) + 1, x)
    pathlib.Path("q.pdf").write_bytes(out)
    subprocess.run(["sips", "-s", "format", "png", "q.pdf", "--out", "q.png"], check=True, capture_output=True)
    image = Image.open("q.png").convert("RGBA")
    flat = Image.new("RGBA", image.size, (255, 255, 255, 255)); flat.alpha_composite(image); gray = flat.convert("L")
    scale = gray.width / w
    black = lambda x, y: any(a <= x < a + c and b <= y < b + d for a, b, c, d in case["black"])
    wrong = sum((gray.getpixel((x, y)) < 128) != black(x / scale, y / scale) for x in range(1, gray.width, 3) for y in range(1, gray.height, 3))
    total = len(range(1, gray.width, 3)) * len(range(1, gray.height, 3))
    print(case["name"], gray.size, "differing samples:", wrong, "of", total, "black samples:", sum(gray.getpixel((x, y)) < 128 for x in range(1, gray.width, 3) for y in range(1, gray.height, 3)))
