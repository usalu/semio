"""🧪️ Dry run of `wave3-oracle.py`: each check must accept a file pymupdf or pypdf made as the editor should and refuse one that is not.

usage: wave3-selftest.py <wave3 fixtures> <work folder>
"""
import pathlib, subprocess, sys, zipfile
import pymupdf, pypdf

fixtures, work = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
oracle = pathlib.Path(__file__).with_name("wave3-oracle.py")
failed = []


def passes(*args):
    return subprocess.run([sys.executable, "-I", str(oracle), *map(str, args)], capture_output=True).returncode == 0


def expect(name, good, bad):
    result = (passes(*good), not passes(*bad))
    print(f"{name}: accepts={result[0]} refuses={result[1]}")
    if result != (True, True):
        failed.append(name)


def placed(name, source):
    doc = pymupdf.open(fixtures / "pages.pdf")
    doc[0].insert_image(pymupdf.Rect(150, 342, 450, 642), filename=str(fixtures / source), keep_proportion=False)
    doc.save(work / f"{name}.pdf")
    return work / f"{name}.pdf"


for source in ["large.jpg", "cmyk.jpg", "exif.jpg", "huge.png", "alpha.png"]:
    expect(f"image {source}", ["image", placed(source, source), fixtures / source, 1], ["image", fixtures / "pages.pdf", fixtures / source, 1])

pictures, quadrants = fixtures / "pictures.pdf", fixtures / "quadrants.jpg"
doc = pymupdf.open(pictures)
doc[0].clean_contents()
content = doc[0].get_contents()[0]
name = doc[0].get_images()[0][7]
doc.update_stream(content, doc.xref_stream(content).replace(f"/{name} Do".encode(), b""))
doc.save(work / "unused.pdf", garbage=0)
expect("retained used", ["retained", pictures, quadrants, "used"], ["retained", pictures, quadrants, "absent"])
expect("retained unused", ["retained", work / "unused.pdf", quadrants, "unused"], ["retained", work / "unused.pdf", quadrants, "used"])
expect("retained absent", ["retained", fixtures / "pages.pdf", quadrants, "absent"], ["retained", pictures, quadrants, "absent"])

with zipfile.ZipFile(work / "images.zip", "w", zipfile.ZIP_DEFLATED) as archive:
    archive.write(quadrants, "image-1-page-1.jpg")
    archive.write(fixtures / "second.jpg", "image-2-page-2.jpg")
expect("zip-images", ["zip-images", work / "images.zip", quadrants, fixtures / "second.jpg"], ["zip-images", work / "images.zip", quadrants, fixtures / "large.jpg"])
with zipfile.ZipFile(work / "pages.zip", "w") as archive:
    archive.write(fixtures / "earlier.pdf", "a.pdf")
    archive.write(fixtures / "later.pdf", "b.pdf")
expect("zip-pages", ["zip-pages", work / "pages.zip", 2, 3], ["zip-pages", work / "pages.zip", 1, 2])

writer = pypdf.PdfWriter(clone_from=fixtures / "tagged.pdf")
writer.add_metadata({"/Title": "Accessible"})
writer._root_object[pypdf.generic.NameObject("/Lang")] = pypdf.generic.TextStringObject("en-US")
document = writer._root_object["/StructTreeRoot"]["/K"].get_object()
document["/K"][0].get_object()[pypdf.generic.NameObject("/Alt")] = pypdf.generic.TextStringObject("A blue square")
writer.write(work / "accessible.pdf")
expect("accessible", ["accessible", work / "accessible.pdf", "Accessible", "en-US", "A blue square"], ["accessible", fixtures / "tagged.pdf", "Accessible", "en-US", "A blue square"])
certified = fixtures / "certified-2.pdf"
writer = pypdf.PdfWriter(certified, incremental=True)
writer.update_page_form_field_values(writer.pages[0], {"note": "filled"}, auto_regenerate=False)
writer.write(work / "filled.pdf")
expect("field", ["field", work / "filled.pdf", "note", "filled"], ["field", certified, "note", "filled"])
expect("annotations", ["annotations", certified, "Widget", 2], ["annotations", certified, "Text", 1])
expect("text", ["text", fixtures / "persist-a.pdf", 1, "Library A"], ["text", fixtures / "persist-b.pdf", 1, "Library A"])
expect("without", ["without", fixtures / "persist-b.pdf", "Library A"], ["without", fixtures / "persist-a.pdf", "Library A"])
for path in ["hostile.pdf", "tagged.pdf"]:
    with pymupdf.open(fixtures / path) as doc:
        print(path, "pymupdf pages", doc.page_count, "pixel", doc[0].get_pixmap(dpi=72).pixel(80, 80))
    print(path, "pypdf resources", list(pypdf.PdfReader(fixtures / path).pages[0]["/Resources"].keys()))
print("compare", subprocess.run([sys.executable, "-I", str(oracle), "compare", str(fixtures / "earlier.pdf"), str(fixtures / "later.pdf")], capture_output=True, text=True).stdout.strip())
sys.exit(f"failed: {failed}" if failed else 0)
