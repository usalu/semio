"""🧪️ Check the merge oracle against independently assembled and corrupted outputs."""
import importlib.machinery
import pathlib
import sys

import pymupdf
import pypdf

sys.dont_write_bytecode = True
oracle = importlib.machinery.SourceFileLoader("merge_pages_neutral", str(pathlib.Path(__file__).with_name("merge-pages-neutral.py"))).load_module()
folder = pathlib.Path(sys.argv[1])
oracle.fixtures(folder)
target = pypdf.PdfReader(folder / "target.pdf")
source = pypdf.PdfReader(folder / "source.pdf")


def write(name, pages):
    writer = pypdf.PdfWriter()
    for page in pages:
        writer.add_page(page)
    path = folder / name
    with path.open("wb") as stream:
        writer.write(stream)
    return path


def rejected(path):
    try:
        oracle.check(path, "merged")
    except AssertionError:
        return
    raise AssertionError("oracle accepted malformed output: " + str(path))


merged = [target.pages[0], source.pages[0], source.pages[1], target.pages[1], target.pages[2]]
oracle.check(write("reference.pdf", merged), "merged")
rejected(write("wrong-order.pdf", [target.pages[0], source.pages[1], source.pages[0], target.pages[1], target.pages[2]]))
rejected(write("missing-page.pdf", merged[:-1]))
bad = pymupdf.open()
page = bad.new_page(width=400, height=500)
page.insert_text((40, 70), oracle.PAGES["T1"][0], fontsize=18)
bad.save(folder / "missing-content.pdf")
bad.close()
incomplete = pypdf.PdfReader(folder / "missing-content.pdf")
rejected(write("missing-payload.pdf", [incomplete.pages[0], *merged[1:]]))
print("pypdf reference and three corrupted merge cases verified")
