from pathlib import Path
import hashlib, re, zlib

ticket = Path(__file__).parent
report = ticket / "unpublished-edit-audit.md"
expected = set(re.findall(r"- `([0-9a-f]{64})`: FileNotFoundError", report.read_text()))
root = Path(".git/objects")
matched = {}
counts = {"objects": 0, "blobs": 0, "skipped": 0}
limit = 16 * 1024 * 1024
for directory in root.iterdir():
    if not directory.is_dir() or not re.fullmatch(r"[a-f0-9]{2}", directory.name):
        continue
    for path in directory.iterdir():
        if not re.fullmatch(r"[a-f0-9]{38}", path.name):
            continue
        try:
            if path.stat().st_size > limit:
                counts["skipped"] += 1
                continue
            decoder = zlib.decompressobj()
            data = decoder.decompress(path.read_bytes(), limit + 128)
            if not decoder.eof:
                counts["skipped"] += 1
                continue
            header, content = data.split(b"\0", 1)
            counts["objects"] += 1
            if not header.startswith(b"blob "):
                continue
            if int(header[5:]) != len(content):
                counts["skipped"] += 1
                continue
            counts["blobs"] += 1
            digest = hashlib.sha256(content).hexdigest()
            if digest in expected:
                object_id = directory.name + path.name
                if hashlib.sha1(data).hexdigest() != object_id:
                    counts["skipped"] += 1
                    continue
                matched.setdefault(digest, []).append(object_id)
        except (OSError, ValueError, zlib.error):
            counts["skipped"] += 1
    print(directory.name, counts["objects"], flush=True)
lines = ["# Loose Git Object Search", "", "Read-only scan of local loose Git objects, bounded to 16 MiB per compressed or decompressed object. Matched objects were verified against both content SHA-256 and Git object SHA-1. Pack files, skipped objects, other stores, and concurrent updates are not covered.", "", "Counts: " + str(counts), ""]
for digest in sorted(expected):
    lines.append("- `" + digest + "`: " + str(matched.get(digest, [])))
(ticket / "unpublished-loose-object-search.md").write_text("\n".join(lines) + "\n")
print("matched", len(matched), "counts", counts, flush=True)
