from pathlib import Path
import hashlib, json, re, subprocess, zlib

ticket = Path(__file__).parent
audit = (ticket / "unpublished-edit-audit.md").read_text()
wanted = set(re.findall(r"- `([0-9a-f]{64})`: FileNotFoundError", audit))
rows = [json.loads(line) for line in Path(".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line]
targets = {}
for row in rows:
    digest = row.get("local", {}).get("sha256")
    if digest in wanted:
        targets.setdefault(row["path"], set()).add(digest)
anchors = ("🏃️script-runtime", "♻️retirement", "🚪️selection", "🧮️units")
trees = {}
errors = 0
for directory in Path(".cache/f/observed").iterdir():
    if not directory.is_dir():
        continue
    for path in directory.iterdir():
        if not re.fullmatch(r"[a-f0-9]{2}", directory.name) or not re.fullmatch(r"[a-f0-9]{38}", path.name):
            continue
        try:
            raw = zlib.decompress(path.read_bytes())
            header, data = raw.split(b"\0", 1)
            if not header.startswith(b"tree ") or hashlib.sha1(raw).hexdigest() != directory.name + path.name:
                errors += 1
                continue
            entries = {}
            pos = 0
            while pos < len(data):
                space = data.index(b" ", pos)
                zero = data.index(b"\0", space)
                mode = data[pos:space]
                name = data[space + 1:zero].decode("utf8")
                oid = data[zero + 1:zero + 21].hex()
                if len(oid) != 40:
                    raise ValueError("short object id")
                entries[name] = (mode, oid)
                pos = zero + 21
            trees[directory.name + path.name] = entries
        except (OSError, ValueError, UnicodeError, zlib.error):
            errors += 1
print("read", len(trees), "trees; errors", errors, flush=True)
found = {}
counts = {}
for path, digests in targets.items():
    parts = path.split("/")
    anchor = next((name for name in anchors if name in parts), None)
    if anchor is None:
        counts[path] = "no anchor"
        continue
    rest = parts[parts.index(anchor) + 1:]
    blobs = set()
    for entries in trees.values():
        entry = entries.get(anchor)
        if entry is None:
            continue
        node = entry[1]
        for part in rest:
            child = trees.get(node, {}).get(part)
            if child is None:
                break
            node = child[1]
        else:
            blobs.add(node)
    matches = set()
    if len(blobs) > 40:
        counts[path] = "refused more than 40 candidates"
        continue
    checked = 0
    for oid in sorted(blobs):
        try:
            result = subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "cat-file", "blob", oid], capture_output=True, timeout=10)
        except subprocess.SubprocessError:
            continue
        if result.returncode:
            continue
        checked += 1
        digest = hashlib.sha256(result.stdout).hexdigest()
        if digest in digests:
            matches.add(digest)
            found.setdefault(digest, []).append(oid)
    counts[path] = str(len(blobs)) + " candidate IDs, " + str(checked) + " readable blobs, " + str(len(matches)) + " matches"
    print(path, counts[path], flush=True)
lines = ["# Observed Tree Blob Search", "", "Read-only bounded search of local observed Git trees. Candidate blobs were located using named path segments and read through Git, then checked by SHA-256. Missing trees, inaccessible objects, unobserved states, skipped candidates and other stores are not covered.", "", "Trees: " + str(len(trees)) + "; parse errors: " + str(errors), ""]
for path, count in counts.items():
    lines.append("- `" + path + "`: " + count)
lines += ["", "## Matched Digests", ""]
for digest in sorted(wanted):
    lines.append("- `" + digest + "`: " + str(found.get(digest, [])))
(ticket / "unpublished-observed-tree-search.md").write_text("\n".join(lines) + "\n")
