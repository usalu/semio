"""🧪️ Verify correct and incorrect page order against the independent-reader oracle."""
import pathlib
import sys

import pymupdf

sys.dont_write_bytecode = True
from importlib.machinery import SourceFileLoader

oracle = SourceFileLoader("page_organization_neutral", str(pathlib.Path(__file__).with_name("page-organization-neutral.py"))).load_module()
folder = pathlib.Path(sys.argv[1])
oracle.fixture(folder)
source = folder / "page-organization.pdf"
for stage, order in oracle.STAGES.items():
    doc = pymupdf.open(source)
    doc.select(order)
    path = folder / (stage + ".pdf")
    doc.save(path)
    doc.close()
    oracle.check(path, stage)
    wrong = "source" if stage != "source" else "moved"
    try:
        oracle.check(path, wrong)
    except AssertionError:
        pass
    else:
        raise AssertionError("accepted wrong page order")
print("page-order oracle positive and negative cases passed")
