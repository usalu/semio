"""🧪️ Reject a reordered long document with an independently checked Find oracle."""
import pathlib
import sys

import pymupdf

sys.dont_write_bytecode = True
from importlib.machinery import SourceFileLoader

oracle = SourceFileLoader("progressive_find_oracle", str(pathlib.Path(__file__).with_name("progressive-find-oracle.py"))).load_module()
folder = pathlib.Path(sys.argv[1]); folder.mkdir(parents=True, exist_ok=True)
source = folder / "source.pdf"; oracle.fixture(source)
doc = pymupdf.open(source); doc.select([1, 0] + list(range(2, oracle.TOTAL))); wrong = folder / "reordered.pdf"; doc.save(wrong); doc.close()
try:
    oracle.verify(wrong)
except AssertionError:
    print("wrong page identity and ordering rejected")
else:
    raise AssertionError("accepted a reordered fixture")
