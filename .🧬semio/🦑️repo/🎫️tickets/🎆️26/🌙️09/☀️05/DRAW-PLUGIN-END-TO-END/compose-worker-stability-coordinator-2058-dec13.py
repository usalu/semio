"""🛡️ Carry the bounded worker sampler into the coordinator's current capacity schema."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "worker-stability-coordinator-2058-dec13"
packed = generated / "worker-stability-candidate-dec13.zip"
before = generated / "worker-stability-candidate-dec13-draw-convergence-1900-peer.zip"
current = generated / "worker-stability-candidate-dec13-2057-draw-peer.zip"
previous_hash = "bb2f692ea8d8cdba115ca0ea33a367f765558bf8d0c2fc9d0dd410891a96e7c1"
current_hash = "30d3ec0afe1d2c8853829cd8ffd10fa9c99d6043afc82ad27cfe66dbe8884610"
key = "linuxProcessReadConcurrency"

def digest(data):
    return sha256(data).hexdigest()

def strip_policy(value):
    hits = []
    def visit(node):
        if isinstance(node, dict):
            if key in node:
                hits.append(node.pop(key))
            for child in node.values():
                visit(child)
        elif isinstance(node, list):
            for child in node:
                visit(child)
    visit(value)
    return hits

with ZipFile(packed) as source, ZipFile(before) as prior, ZipFile(current) as peer:
    final = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    path, = (n for n in final["bases"] if n.endswith("🌡️host-capacity/🧬️schema/🔣️.json"))
    assert guard["guardFailures"] == {path: [previous_hash, current_hash]}
    assert final["bases"][path] == previous_hash
    old = prior.read("peer/" + previous_hash)
    new = peer.read("peer/" + current_hash)
    candidate = source.read("tree/" + path)
    assert digest(old) == previous_hash and digest(new) == current_hash
    assert digest(candidate) == final["outputs"][path]
    original_lines = old.decode().splitlines(keepends=True)
    candidate_lines = candidate.decode().splitlines(keepends=True)
    merged = new.decode()
    additions = 0
    for tag, start, stop, lower, upper in difflib.SequenceMatcher(None, original_lines, candidate_lines, autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        assert tag == "insert" and stop == start and upper == lower + 1 and key in candidate_lines[lower]
        context = "".join(original_lines[start - 1:start + 1])
        assert merged.count(context) == 1
        merged = merged.replace(context, original_lines[start - 1] + candidate_lines[lower] + original_lines[start], 1)
        additions += 1
    assert additions == 3
    updated = merged.encode()
    normalized = json.loads(updated)
    values = strip_policy(normalized)
    assert values == strip_policy(json.loads(candidate)) and len(values) == 3 and values[0] == 16
    assert normalized == json.loads(new)
    assert normalized["definitions"]["Protocol"]["const"]["grantFormat"] == 9
    final["id"] = name
    final["parent"] = {"name": packed.name, "sha256": digest(packed.read_bytes())}
    final["bases"][path] = current_hash
    final["outputs"][path] = digest(updated)
    for part in final["bases"]:
        assert final["bases"][part] == guard["effective"][part]["sha256"], part
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = updated if part == path else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(digest(result.read_bytes()), digest(updated))
