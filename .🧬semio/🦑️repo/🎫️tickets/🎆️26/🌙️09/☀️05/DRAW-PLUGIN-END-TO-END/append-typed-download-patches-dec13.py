"""📦 Append exact staged-source patches while preserving their coordinator bases."""
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
parent, parent_hash, name, *patches = sys.argv[1:]
assert patches and all(Path(value).name == value for value in (parent, name, *patches))
source_path = generated / parent

def digest(value):
    return sha256(value).hexdigest()

assert digest(source_path.read_bytes()) == parent_hash

def read_patch(patch):
    result = {}
    current = None
    hunk = None
    for line in patch.splitlines(keepends=True):
        if line.startswith("--- a/"):
            current = line[6:].strip()
            assert current not in result
            result[current] = []
        elif line.startswith("+++ b/"):
            assert current == line[6:].strip()
        elif line.startswith("@@"):
            match = re.match(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", line)
            assert match, line
            old_start, old_length, new_start, new_length = (int(value) if value is not None else 1 for value in match.groups())
            hunk = (old_start, old_length, new_start, new_length, [], [])
            result[current].append(hunk)
        else:
            assert hunk is not None and line[0] in " +-", line
            if line[0] != "+":
                hunk[4].append(line[1:])
            if line[0] != "-":
                hunk[5].append(line[1:])
    return result

def apply_hunks(source, hunks):
    lines = source.decode().splitlines(keepends=True)
    output = []
    position = 0
    for old_start, old_length, new_start, new_length, before, after in hunks:
        start = old_start - 1 if old_length else old_start
        target = new_start - 1 if new_length else new_start
        assert position <= start and len(before) == old_length and len(after) == new_length
        assert lines[start:start + old_length] == before, (start, [(i,repr(a),repr(b)) for i,(a,b) in enumerate(zip(lines[start:start + old_length],before)) if a!=b][:3])
        output.extend(lines[position:start])
        assert len(output) == target
        output.extend(after)
        position = start + old_length
    output.extend(lines[position:])
    return "".join(output).encode()

with ZipFile(source_path) as source:
    manifest = json.loads(source.read("stage.json"))
    entries = [path.removeprefix("tree/") for path in source.namelist() if path.startswith("tree/")]
    assert len(entries) == len(set(entries))
    assert set(entries) == manifest["outputs"].keys() == manifest["bases"].keys()
    content = {path: source.read("tree/" + path) for path in entries}
    for path, data in content.items():
        assert digest(data) == manifest["outputs"][path], path
    incorporated = []
    for patch in patches:
        patch_path = ticket / (patch + ".guarded.patch")
        guards = json.loads((ticket / (patch + ".guards.json")).read_text())
        changes = read_patch(patch_path.read_bytes().decode())
        assert guards.keys() == changes.keys()
        for path, hunks in changes.items():
            previous = content[path]
            assert digest(previous) == guards[path], path
            updated = apply_hunks(previous, hunks)
            assert updated != previous, path
            content[path] = updated
            manifest["outputs"][path] = digest(updated)
        incorporated.append({"name": patch_path.name, "sha256": digest(patch_path.read_bytes())})
    manifest.update(id=name, parent={"name": parent, "sha256": parent_hash}, patches=incorporated)
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path, checksum in sorted(manifest["outputs"].items()):
            payload = content[path]
            assert digest(payload) == checksum, path
            archive.writestr(ZipInfo("tree/" + path), payload, compress_type=ZIP_DEFLATED)
print(digest(result.read_bytes()), len(manifest["outputs"]))
