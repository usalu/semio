"""🔎️ `stored-scan.py <picture> <storage.json>` prints, as JSON, which stored values hold each marker in any compressed layer (the
decoder of `decode-archive.py`), and which values were too large to search."""
import base64, json, pathlib, sys

exec(pathlib.Path(__file__).with_name("decode-archive.py").read_text().split("for path in sys.argv[2:]")[0])
found, skipped = {mark: [] for mark in NEEDLES}, []
for row in json.load(open(sys.argv[2])):
    data, where = base64.b64decode(row["base64"]), row["where"].replace("\\u0000", " ")
    if len(data) > 200_000:
        skipped.append(where)
        continue
    for mark in hits(data):
        found[mark].append(where)
print(json.dumps({"hits": found, "skipped": skipped}))
