"""🕰️ Shows every published version of one path and which of the given words each holds."""
import hashlib, json, pathlib, sys, time
path, words = sys.argv[1], sys.argv[2:]
rows = {}
for segment in (pathlib.Path.home() / ".frz-native/segcache").iterdir():
    data = segment.read_bytes()
    if path.encode() not in data: continue
    for line in data.splitlines():
        if path.encode() not in line: continue
        row = json.loads(line)
        if row["path"] == path: rows[row["hlc"]] = row
for hlc, row in sorted(rows.items())[-14:]:
    sha = row.get("sha256") or ""
    blob = next((c for c in (pathlib.Path("/Volumes/semio-store/v1/blobs") / sha[:2] / sha, pathlib.Path("/Volumes/semio-store/v1/blobs") / sha) if sha and c.is_file()), None)
    text = blob.read_bytes() if blob else b""
    print(time.strftime("%d.%m %H:%M", time.localtime(int(hlc.split("-")[0]) / 1000)), hlc.split("-", 2)[2], sha[:8], len(text), {w: text.count(w.encode()) for w in words} if blob else "no content")
live = pathlib.Path("/Users/ueli/Documents/semio") / path
print("live", hashlib.sha256(live.read_bytes()).hexdigest()[:8], {w: live.read_bytes().count(w.encode()) for w in words})
