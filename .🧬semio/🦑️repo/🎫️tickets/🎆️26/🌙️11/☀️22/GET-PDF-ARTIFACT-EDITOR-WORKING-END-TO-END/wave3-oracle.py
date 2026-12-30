"""🧾️ Fixtures and third-party checks (pymupdf, pypdf, zipfile) of `sweep-persistence.ts`, `sweep-removal.ts` and `sweep-wave3.ts`.

usage: wave3-oracle.py fixtures <dir> <signature documents.json>
     | retained <pdf> <jpeg> used|unused|absent | image <pdf> <source> <count> | zip-images <zip> <jpeg> ... | zip-pages <zip> <pages> ...
     | accessible <pdf> <title> <language> <alternative> | typed <pdf> <text> | text <pdf> <page> <marker> | without <pdf> <marker>
     | field <pdf> <name> <value> | annotations <pdf> <subtype> <count> | compare <pdf> <pdf>
Fixtures with photographs are written by `sweep-wave3.ts` with sharp, before this script embeds them.
"""
import base64
import difflib
import io
import json
import pathlib
import sys
import unicodedata
import zipfile

import pymupdf
import pypdf

COLORS = [(1, 0, 0), (0, 0.8, 0), (0, 0, 1), (1, 0, 1)]


def marked(doc, index, body):
    page = doc.new_page(width=612, height=792)
    page.draw_rect(pymupdf.Rect(40, 40, 120, 120), color=None, fill=COLORS[index % 4])
    page.insert_text((72, 200), body, fontsize=24)
    return page


def write(path, bodies):
    doc = pymupdf.open()
    for index, body in enumerate(bodies):
        marked(doc, index, body)
    doc.save(str(path), deflate=False)


def raw(path, objects, root=1):
    out, offsets = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n"), {}
    for number, body in sorted(objects.items()):
        offsets[number] = len(out)
        out += b"%d 0 obj\n" % number + body + b"\nendobj\n"
    start, size = len(out), max(objects) + 1
    out += b"xref\n0 %d\n0000000000 65535 f \n" % size
    for number in range(1, size):
        out += b"%010d 00000 %s \n" % (offsets.get(number, 0), b"n" if number in offsets else b"f")
    out += b"trailer\n<< /Size %d /Root %d 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (size, root, start)
    path.write_bytes(bytes(out))


def stream(head, data):
    return b"<< %s /Length %d >>\nstream\n" % (head, len(data)) + data + b"\nendstream"


def tagged(path):
    content = b"1 0 0 rg 40 672 80 80 re f /Figure << /MCID 0 >> BDC 0 0 1 rg 100 300 200 200 re f EMC"
    raw(path, {
        1: b"<< /Type /Catalog /Pages 2 0 R /MarkInfo << /Marked true >> /StructTreeRoot 5 0 R >>",
        2: b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        3: b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << >> /StructParents 0 >>",
        4: stream(b"", content),
        5: b"<< /Type /StructTreeRoot /K 6 0 R /ParentTree 8 0 R >>",
        6: b"<< /Type /StructElem /S /Document /P 5 0 R /K [7 0 R] >>",
        7: b"<< /Type /StructElem /S /Figure /P 6 0 R /Pg 3 0 R /K 0 >>",
        8: b"<< /Nums [0 [7 0 R]] >>",
    })


def hostile(path):
    long_name = b"M" * 200
    pixels = bytes([0, 0, 255]) * 16
    raw(path, {
        1: b"<< /Type /Catalog /Pages 2 0 R >>",
        2: b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        3: b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /XObject << /#FF 5 0 R /%s 6 0 R >> >> >>" % long_name,
        4: stream(b"", b"1 0 0 rg 40 672 80 80 re f q 100 0 0 100 100 400 cm /#FF Do Q"),
        5: stream(b"/Type /XObject /Subtype /Image /Width 4 /Height 4 /ColorSpace /DeviceRGB /BitsPerComponent 8 /SMask 6 0 R", pixels),
        6: stream(b"/Type /XObject /Subtype /Image /Width 4 /Height 4 /ColorSpace /DeviceGray /BitsPerComponent 8", bytes([255]) * 16),
    })


def fixtures(folder, documents):
    folder.mkdir(parents=True, exist_ok=True)
    write(folder / "secret.pdf", ["TOPSECRETALPHA7", "Harmless second page"])
    write(folder / "persist-a.pdf", ["Library A"])
    write(folder / "persist-b.pdf", ["Library B", "Library B two"])
    write(folder / "pages.pdf", [f"Page body {index + 1}" for index in range(4)])
    write(folder / "earlier.pdf", ["The quick brown fox", "Same second page"])
    write(folder / "later.pdf", ["The quick red fox", "Same second page", "A new third page"])
    doc = pymupdf.open()
    for index, name in enumerate(["quadrants.jpg", "second.jpg"]):
        page = marked(doc, index, f"Picture page {index + 1}")
        page.insert_image(pymupdf.Rect(150, 342, 450, 642), filename=str(folder / name), keep_proportion=False)
    marked(doc, 2, "Picture page 3")
    doc.save(str(folder / "pictures.pdf"), deflate=False)
    tagged(folder / "tagged.pdf")
    hostile(folder / "hostile.pdf")
    data = json.loads(pathlib.Path(documents).read_text())
    for case in data["cases"]:
        if case["name"] in ("certified-1", "certified-2", "certified-3"):
            (folder / f"{case['name']}.pdf").write_bytes(base64.b64decode(case["data"]))
    body = base64.encodebytes(base64.b64decode(data["authority"])).decode()
    clean_certified(folder, pathlib.Path(documents).with_name("\U0001F40D\ufe0fdocuments.py"))
    (folder / "authority.pem").write_text((folder / "clean-authority.pem").read_text())


def clean_certified(folder, generator):
    """🏅️ The certified fixtures again, signed here with the signature module's own generator but without the page's dangling reference, which an editor's first new object would otherwise fill."""
    import importlib.util
    import subprocess
    import tempfile

    spec = importlib.util.spec_from_file_location("signed_documents", generator)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    original = module.base_objects
    module.base_objects = lambda: {number: body.replace(b" /XObject << /Late 20 0 R >>", b"") for number, body in original().items()}
    with tempfile.TemporaryDirectory() as temporary:
        work = pathlib.Path(temporary)
        run = lambda *arguments: subprocess.run(["openssl", *arguments], cwd=work, check=True, capture_output=True)
        (work / "ca.cnf").write_text("[req]\ndistinguished_name=dn\nprompt=no\n[dn]\nCN=Semio TEST Authority\nO=TEST MATERIAL\n[ca]\nbasicConstraints=critical,CA:TRUE\nkeyUsage=critical,keyCertSign\n[leaf]\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n")
        run("genrsa", "-out", "ca.key", "2048")
        run("req", "-x509", "-new", "-sha256", "-key", "ca.key", "-days", "36500", "-config", "ca.cnf", "-extensions", "ca", "-out", "ca.pem")
        (work / "rsa.cnf").write_text((work / "ca.cnf").read_text().replace("CN=Semio TEST Authority", "CN=TEST Signer rsa"))
        run("genrsa", "-out", "rsa.key", "2048")
        run("req", "-new", "-sha256", "-key", "rsa.key", "-config", "rsa.cnf", "-out", "rsa.csr")
        run("x509", "-req", "-sha256", "-in", "rsa.csr", "-CA", "ca.pem", "-CAkey", "ca.key", "-set_serial", "2", "-days", "36500", "-extfile", "rsa.cnf", "-extensions", "leaf", "-out", "rsa.pem")
        for level in (1, 2, 3):
            (folder / f"certified-{level}.pdf").write_bytes(module.sign(work, None, "rsa", certify=level))
        (folder / "clean-authority.pem").write_text((work / "ca.pem").read_text())


def read(path):
    mu = pymupdf.open(path)
    py = pypdf.PdfReader(path)
    assert mu.page_count == len(py.pages) > 0, (mu.page_count, len(py.pages))
    return mu, py


def streams(py):
    for number in range(1, py.trailer["/Size"]):
        try:
            value = py.get_object(pypdf.generic.IndirectObject(number, 0, py))
        except Exception:
            continue
        if hasattr(value, "get") and value.get("/Subtype") == "/Image":
            yield value


def retained(path, jpeg, state):
    original = pathlib.Path(jpeg).read_bytes()
    mu, py = read(path)
    held = original in pathlib.Path(path).read_bytes() or any(value._data == original for value in streams(py))
    drawn = any(mu.extract_image(entry[0])["image"] == original for page in mu for entry in page.get_images(full=True) if page.get_image_rects(entry[0]))
    found = "used" if drawn else "unused" if held else "absent"
    assert found == state, f"the picture bytes are {found}"


def samples(mu, xref):
    pixmap = pymupdf.Pixmap(mu, xref)
    return pixmap.width, pixmap.height, bytes(pixmap.samples)


def image(path, source, count):
    original = pathlib.Path(source).read_bytes()
    mu, py = read(path)
    found = 0
    if source.endswith(".jpg"):
        found = sum(value._data == original and value["/Filter"] in ("/DCTDecode", ["/DCTDecode"]) for value in streams(py))
    else:
        wanted = pymupdf.Pixmap(source)
        base = pymupdf.Pixmap(wanted, 0) if wanted.alpha else wanted
        for entry in mu[0].get_images(full=True):
            width, height, data = samples(mu, entry[0])
            if (width, height, data) != (base.width, base.height, bytes(base.samples)):
                continue
            if wanted.alpha:
                assert entry[1], "the transparency was dropped"
                assert samples(mu, entry[1])[2] == bytes(wanted.samples)[wanted.n - 1::wanted.n], "the soft mask differs from the alpha channel"
            found += 1
    assert found == int(count), f"{found} pictures equal the source file, expected {count}"


def zip_images(path, *jpegs):
    with zipfile.ZipFile(path) as archive:
        entries = [archive.read(name) for name in archive.namelist() if not name.endswith(".txt")]
    wanted = [pathlib.Path(jpeg).read_bytes() for jpeg in jpegs]
    assert len(entries) == len(wanted) and all(entry in entries for entry in wanted), [len(entry) for entry in entries]


def zip_pages(path, *counts):
    with zipfile.ZipFile(path) as archive:
        found = [len(pypdf.PdfReader(io.BytesIO(archive.read(name))).pages) for name in sorted(archive.namelist())]
    assert found == [int(count) for count in counts], found


def accessible(path, title, language, alternative):
    mu, py = read(path)
    root = py.trailer["/Root"]
    assert py.metadata.title == title == mu.metadata["title"], (py.metadata, mu.metadata)
    assert str(root["/Lang"]) == language, root.get("/Lang")

    def figures(node):
        node = node.get_object()
        if isinstance(node, list):
            return [found for item in node for found in figures(item)]
        if not hasattr(node, "get"):
            return []
        own = [str(node.get("/Alt", ""))] if node.get("/S") == "/Figure" else []
        return own + (figures(node["/K"]) if "/K" in node else [])

    found = figures(root["/StructTreeRoot"])
    assert found == [alternative], found


def typed(path, text):
    mu, py = read(path)
    flat = lambda value: "".join(unicodedata.normalize("NFKC", value).split())
    wanted = {flat(text), flat(text[::-1]), flat(" ".join(reversed(text.split())))}
    for found in (mu[0].get_text(), py.pages[0].extract_text()):
        assert any(value in flat(found) for value in wanted), (text, found)


def text(path, page, marker):
    mu, py = read(path)
    found = [mu[int(page) - 1].get_text(), py.pages[int(page) - 1].extract_text()]
    assert all(marker in value for value in found), (marker, found)


def without(path, marker):
    mu, py = read(path)
    assert all(marker not in page.get_text() for page in mu) and all(marker not in page.extract_text() for page in py.pages), marker


def field(path, name, value):
    _, py = read(path)
    found = py.get_fields()[name].value
    assert str(found) == value, found


def annotations(path, subtype, count):
    _, py = read(path)
    found = sum(item.get_object()["/Subtype"] == f"/{subtype}" for page in py.pages for item in page.get("/Annots", []))
    assert found == int(count), found


def compare(earlier, later):
    words = [[word for page in pypdf.PdfReader(path).pages for word in page.extract_text().split()] for path in (earlier, later)]
    print(json.dumps([[tag, words[0][a:b], words[1][c:d]] for tag, a, b, c, d in difflib.SequenceMatcher(None, *words, autojunk=False).get_opcodes() if tag != "equal"]))


CHECKS = {"retained": retained, "image": image, "zip-images": zip_images, "zip-pages": zip_pages, "accessible": accessible, "typed": typed, "text": text, "without": without, "field": field, "annotations": annotations}

if __name__ == "__main__":
    command, *arguments = sys.argv[1:]
    if command == "fixtures":
        fixtures(pathlib.Path(arguments[0]), arguments[1])
    elif command == "compare":
        compare(*arguments)
        sys.exit(0)
    else:
        CHECKS[command](*arguments)
    print(f"ok {command}")
