"""💾️ Saves the newest version the fleet has of the given files, read from the replica checkpoint and the shared blob store.

Usage: python3 save-authors.py <repository root> <target directory> <file> …
"""
import hashlib, os, re, sys

root, target, files = sys.argv[1], sys.argv[2], sys.argv[3:]
with open(os.path.join(root, ".cache/f/state.ckp"), "rb") as source:
    checkpoint = source.read()
for path in files:
    found = re.search(re.escape(('["' + path + '","').encode()) + rb'([0-9a-f]+)"', checkpoint)
    digest = found[1].decode() if found else ""
    blob = os.path.join("/Volumes/semio-store/v1/blobs", digest[:2], digest)
    if not digest or not os.path.exists(blob):
        print("NOT SAVED", path)
        continue
    with open(blob, "rb") as source:
        data = source.read()
    if hashlib.sha256(data).hexdigest() != digest:
        print("DAMAGED", path)
        continue
    place = os.path.join(target, path)
    os.makedirs(os.path.dirname(place), exist_ok=True)
    with open(place, "wb") as output:
        output.write(data)
    with open(os.path.join(root, path), "rb") as source:
        live = source.read()
    print("saved", len(data), "bytes, live is", "the same" if live == data else "the held version", path[-90:])
