"""🧾️ Compares the source files of a release receipt with what still exists: live tree, kept bytes of the replica, store blobs. Read only. usage: python3 receipt-coverage.py <receipt.json> <lost.json> <out.json>"""
import collections, hashlib, json, os, sys
from concurrent.futures import ThreadPoolExecutor
root = "/Users/ueli/Documents/semio"
receipt, lost = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
strings, base = receipt["strings"], receipt["cwd"] + "/"
wanted = {}
for row in receipt["inputs"]:
    if row[1] == "file" and strings[row[0]].startswith(base): wanted[strings[row[0]][len(base):]] = row[2]
for index, digest in receipt["invocationInputs"]:
    if digest and strings[index].startswith(base): wanted[strings[index][len(base):]] = digest
kept = {version["sha"]: version["file"] for row in lost.values() for version in row["versions"]}
sha = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest()
def find(item):
    path, digest = item
    live = f"{root}/{path}"
    if os.path.isfile(live) and sha(live) == digest: return path, digest, "live", live
    if digest in kept: return path, digest, "kept", kept[digest]
    blob = f"/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}"
    if os.path.isfile(blob): return path, digest, "store", blob
    return path, digest, "missing" if os.path.isfile(live) else "missing-gone", live
with ThreadPoolExecutor(48) as pool: rows = list(pool.map(find, wanted.items()))
json.dump(rows, open(sys.argv[3], "w"), ensure_ascii=False)
print(len(rows), collections.Counter(row[2] for row in rows))
for row in rows:
    if row[2].startswith("missing"): print(row[2], row[0][-130:])
