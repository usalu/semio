"""🧪️ Verify the attachment oracle against valid and incorrect document states."""
import pathlib
import sys

import pymupdf

sys.dont_write_bytecode = True
from importlib.machinery import SourceFileLoader

oracle = SourceFileLoader("attachment_neutral", str(pathlib.Path(__file__).with_name("attachment-neutral.py"))).load_module()
folder = pathlib.Path(sys.argv[1])
oracle.fixture(folder)
source = folder / "attachment-source.pdf"
doc = pymupdf.open(source)
doc.embfile_add(oracle.ADDED, oracle.contents(folder)[oracle.ADDED], filename=oracle.ADDED)
added = folder / "added.pdf"
doc.save(added)
doc.close()
oracle.check(folder, added, "added")
doc = pymupdf.open(added)
doc.embfile_del(oracle.ORIGINAL)
removed = folder / "removed.pdf"
doc.save(removed)
doc.close()
oracle.check(folder, removed, "removed")
oracle.downloaded(folder, oracle.ADDED, folder / oracle.ADDED)
for path, stage in ((source, "added"), (added, "removed"), (removed, "source")):
    try:
        oracle.check(folder, path, stage)
    except AssertionError:
        pass
    else:
        raise AssertionError("accepted wrong attachment state")
try:
    oracle.downloaded(folder, oracle.ORIGINAL, folder / oracle.ADDED)
except AssertionError:
    pass
else:
    raise AssertionError("accepted incorrect download")
print("attachment oracle positive and negative cases passed")
