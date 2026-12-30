"""🖼️ Neutral image-export fixture and independent PDF/ZIP verification."""
import collections
import hashlib
import pathlib
import sys
import zipfile

import pymupdf
import pypdf


def digest(data):
    return hashlib.sha256(data).hexdigest()


def images(pdf):
    mu = pymupdf.open(pdf)
    py = pypdf.PdfReader(pdf)
    assert len(mu) == len(py.pages) == 3
    expected_text = ["Export image one", "Export image two", "No image here"]
    assert all(text in mu[i].get_text() and text in py.pages[i].extract_text() for i, text in enumerate(expected_text))
    mu_images = []
    py_images = []
    for i in range(3):
        found = [entry for entry in mu[i].get_images(full=True) if mu[i].get_image_rects(entry[0])]
        mu_images.extend(mu.extract_image(entry[0])["image"] for entry in found)
        resources = py.pages[i]["/Resources"].get_object()
        objects = resources.get("/XObject")
        objects = objects.get_object() if objects else {}
        py_images.extend(obj.get_object().get_data() for obj in objects.values() if obj.get_object().get("/Subtype") == "/Image")
    assert collections.Counter(map(digest, mu_images)) == collections.Counter(map(digest, py_images))
    assert len(mu_images) == 2 and len(set(map(digest, mu_images))) == 2
    return mu_images


def make(folder):
    folder.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    sources = []
    for index, color in enumerate(((210, 35, 40), (20, 90, 210))):
        width, height = 32 + index * 8, 24
        picture = pymupdf.Pixmap(pymupdf.csRGB, width, height, bytes(color) * width * height, False)
        data = picture.tobytes("jpg")
        sources.append(data)
        (folder / ("source-" + str(index + 1) + ".jpg")).write_bytes(data)
        page = doc.new_page(width=400, height=500)
        page.insert_text((36, 60), ("Export image one", "Export image two")[index])
        page.insert_image(pymupdf.Rect(60, 120, 300, 300), stream=data)
    doc.new_page(width=400, height=500).insert_text((36, 60), "No image here")
    path = folder / "image-export.pdf"
    doc.save(path)
    doc.close()
    assert collections.Counter(map(digest, images(path))) == collections.Counter(map(digest, sources))
    print("fixture: two independent readers agree on image bytes and all three page texts")


def verify(folder, archive):
    expected = collections.Counter(map(digest, images(folder / "image-export.pdf")))
    with zipfile.ZipFile(archive) as zipped:
        files = [entry for entry in zipped.infolist() if not entry.is_dir()]
        assert len(files) == 2, "expected exactly two exported files"
        assert all(not pathlib.PurePosixPath(entry.filename).is_absolute() and ".." not in pathlib.PurePosixPath(entry.filename).parts for entry in files)
        actual = []
        for entry in files:
            data = zipped.read(entry)
            assert digest(data) in expected, "unexpected image bytes"
            decoded = pymupdf.Pixmap(data)
            assert decoded.width in (32, 40) and decoded.height == 24
            assert data.startswith(b"\xff\xd8")
            actual.append(digest(data))
    assert collections.Counter(actual) == expected, "ZIP image bytes differ from PDF source"
    print("zip: both independently extracted PDF images preserved and decoded")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture":
        make(pathlib.Path(sys.argv[2]))
    elif len(sys.argv) == 4 and sys.argv[1] == "zip":
        verify(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]))
    else:
        raise SystemExit("usage: image-export-neutral.py fixture <folder> | zip <folder> <download.zip>")
