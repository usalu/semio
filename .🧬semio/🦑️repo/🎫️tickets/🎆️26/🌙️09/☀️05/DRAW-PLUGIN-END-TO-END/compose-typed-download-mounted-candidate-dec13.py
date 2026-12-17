"""📦 Compose independently guarded shell, actor, and signed download changes."""
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-mounted-candidate-dec13"
common_name = "wgpu-typed-download-ack-preflight-dec13"
shell_name = "wgpu-typed-download-shell-retirement-dec13"
signed_name = "wgpu-typed-download-signed-current-owner-test-dec13"
expected = {
    common_name: "7c7e0fd3de0e129ef1b3f203d6fe8d8247892a74ee0bc89a4189d078ea8c9f11",
    shell_name: "ce944d1466075945e5581cfe68da30bb4c080d3f0e53be1eaf2d0ebb9c93583b",
    signed_name: "06d1092cf7462d27c57c65ef503fc14b63134f54006846b320ba0fc08c4a5efa",
}
capture = generated / (shell_name + "-ordinary-dependencies-peer.zip")
driver_patch = ticket / "typed-download-preack-driver-dec13.guarded.patch"
driver_bases = json.loads((ticket / "typed-download-preack-driver-dec13.guards.json").read_text())

def digest(value):
    return sha256(value).hexdigest()

def verified_zip(stage):
    path = generated / (stage + ".zip")
    assert digest(path.read_bytes()) == expected[stage]
    return ZipFile(path)

def load(archive):
    manifest = json.loads(archive.read("stage.json"))
    entries = [path.removeprefix("tree/") for path in archive.namelist() if path.startswith("tree/")]
    assert len(entries) == len(set(entries))
    assert set(entries) == manifest["outputs"].keys() == manifest["bases"].keys()
    content = {path: archive.read("tree/" + path) for path in entries}
    for path, data in content.items():
        assert digest(data) == manifest["outputs"][path], path
    return manifest, content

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

with verified_zip(common_name) as common, verified_zip(shell_name) as shell, verified_zip(signed_name) as signed, ZipFile(capture) as peer:
    baseline, _ = load(common)
    shell_manifest, content = load(shell)
    signed_manifest, signed_content = load(signed)
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    nonoverlap = []
    for path, output in signed_manifest["outputs"].items():
        original = baseline["outputs"].get(path)
        if path in shell_manifest["bases"]:
            assert signed_manifest["bases"][path] == shell_manifest["bases"][path]
        if output == original:
            continue
        assert shell_manifest["outputs"].get(path) in (original, output), path
        content[path] = signed_content[path]
        shell_manifest["outputs"][path] = output
        shell_manifest["bases"][path] = signed_manifest["bases"][path]
        nonoverlap.append(path)

    changes = read_patch(driver_patch.read_bytes().decode())
    assert changes.keys() == driver_bases.keys()
    for path, hunks in changes.items():
        exact = guard["effective"][path]["sha256"]
        if path in content:
            assert shell_manifest["bases"][path] == exact
            source = content[path]
        else:
            source = peer.read("peer/" + exact)
            assert digest(source) == exact
        assert digest(source) == driver_bases[path], path
        payload = apply_hunks(source, hunks)
        assert payload != source
        content[path] = payload
        shell_manifest["outputs"][path] = digest(payload)
        shell_manifest["bases"][path] = exact

    shell_manifest.update(id=name, parent={"name": shell_name + ".zip", "sha256": expected[shell_name]},
                          signed_overlay={"name": signed_name + ".zip", "sha256": expected[signed_name]},
                          actor_patch={"name": driver_patch.name, "sha256": digest(driver_patch.read_bytes())})
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(shell_manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(shell_manifest["outputs"].items()):
            payload = content[part]
            assert digest(payload) == checksum, part
            archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)
print(digest(result.read_bytes()), len(shell_manifest["outputs"]), len(nonoverlap), len(changes))
