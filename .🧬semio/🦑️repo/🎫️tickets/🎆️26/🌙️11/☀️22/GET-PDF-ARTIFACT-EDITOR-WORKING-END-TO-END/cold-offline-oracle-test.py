"""🧪️ Verify positive and negative cold-offline two-reader evidence."""
import pathlib
import sys

import pymupdf

sys.dont_write_bytecode = True
from importlib.machinery import SourceFileLoader

oracle = SourceFileLoader("cold_offline_oracle", str(pathlib.Path(__file__).with_name("cold-offline-oracle.py"))).load_module()
folder = pathlib.Path(sys.argv[1]); folder.mkdir(parents=True, exist_ok=True)
source = folder / "source.pdf"; oracle.fixture(source)
doc = pymupdf.open(source); doc[0].insert_text((36, 100), oracle.MARKERS[1]); online = folder / "online.pdf"; doc.save(online); doc.close()
oracle.verify(online, "online")
doc = pymupdf.open(online); doc[0].insert_text((36, 140), oracle.MARKERS[2]); offline = folder / "offline.pdf"; doc.save(offline); doc.close()
oracle.verify(offline, "offline")
for path, stage in ((source, "online"), (online, "offline"), (offline, "online")):
    try:
        oracle.verify(path, stage)
    except AssertionError:
        pass
    else:
        raise AssertionError("accepted wrong marker state")
print("cold-offline oracle positive and negative cases passed")
