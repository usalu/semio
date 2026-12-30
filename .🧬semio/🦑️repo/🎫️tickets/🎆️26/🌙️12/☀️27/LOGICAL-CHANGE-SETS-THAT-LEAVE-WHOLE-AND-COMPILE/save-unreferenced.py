"""save-unreferenced.py: clones the contents of a list made by unreferenced-contents.py out of the store and checks every copy; never writes into the store. Can be repeated.

usage: python3 -I save-unreferenced.py <list file> <new or earlier target folder>
"""
import ctypes
import hashlib
import os
import shutil
import sys
import time
from concurrent.futures import ThreadPoolExecutor

STORE, clone = "/Users/Shared/semio-store/v1/blobs/", ctypes.CDLL(None, use_errno=True).clonefile


def save(row):
    sha, size = row.split()[:2]
    source, target = STORE + sha[:2] + "/" + sha, f"{sys.argv[2]}/{sha[:2]}/{sha}"
    try:
        if not os.path.exists(target) and clone(source.encode(), target.encode(), 0) != 0:
            shutil.copy2(source, target)
        with open(target, "rb") as copy:
            digest = hashlib.sha256()
            while part := copy.read(1 << 20):
                digest.update(part)
        return "saved" if digest.hexdigest() == sha and os.path.getsize(target) == int(size) else "WRONG " + sha
    except FileNotFoundError:
        return "gone from the store " + sha


rows, begun = open(sys.argv[1], encoding="utf8").read().splitlines(), time.time()
for prefix in {row[:2] for row in rows}:
    os.makedirs(f"{sys.argv[2]}/{prefix}", exist_ok=True)
with ThreadPoolExecutor(4) as pool:
    results = list(pool.map(save, rows, chunksize=64))
shutil.copyfile(sys.argv[1], sys.argv[2] + "/list.txt")
print(results.count("saved"), "of", len(rows), "saved and checked,", f"{time.time() - begun:.0f} s", *[text for text in results if text != "saved"][:10], sep="\n" if results.count("saved") != len(rows) else " ")
