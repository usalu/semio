"""📦 Combine independent batch changes over the same verified source bytes."""

from hashlib import sha256
from io import BytesIO
import json
from os import link
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name, base_name, base_hash, host_name, host_hash, native_name, native_hash = sys.argv[1:]
assert all(Path(value).name == value for value in (name, base_name, host_name, native_name))


def digest(data):
    return sha256(data).hexdigest()


def load(archive_name, expected_hash):
    data = (generated / archive_name).read_bytes()
    assert digest(data) == expected_hash, archive_name
    with ZipFile(BytesIO(data)) as archive:
        manifest = json.loads(archive.read("stage.json"))
        members = archive.namelist()
        assert len(set(members)) == len(members), archive_name
        assert set(members) == {"stage.json", *("tree/" + path for path in manifest["outputs"])}, archive_name
        assert manifest["bases"].keys() == manifest["outputs"].keys(), archive_name
        content = {path: archive.read("tree/" + path) for path in manifest["outputs"]}
        for path, payload in content.items():
            assert digest(payload) == manifest["outputs"][path], path
    return manifest, content


base, original = load(base_name, base_hash)
host, output = load(host_name, host_hash)
native, native_content = load(native_name, native_hash)
for candidate in (host, native):
    assert base["bases"].keys() <= candidate["bases"].keys()
    for path, checksum in base["bases"].items():
        assert candidate["bases"][path] == checksum, path

bases = host["bases"].copy()
applied = []
for path, payload in native_content.items():
    if original.get(path) == payload:
        continue
    assert output.get(path) == original.get(path), path
    if path in bases:
        assert bases[path] == native["bases"][path], path
    bases[path] = native["bases"][path]
    output[path] = payload
    applied.append(path)
assert applied

manifest = dict(
    host,
    id=name,
    bases=bases,
    outputs={path: digest(payload) for path, payload in output.items()},
    parent={"name": host_name, "sha256": host_hash},
    native={"name": native_name, "sha256": native_hash, "paths": sorted(applied)},
    common={"name": base_name, "sha256": base_hash},
)
result = generated / (name + ".zip")
with TemporaryDirectory(dir=generated) as temporary:
    scratch = Path(temporary) / "stage.zip"
    with ZipFile(scratch, "w") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), ZIP_DEFLATED)
        for path, payload in sorted(output.items()):
            archive.writestr(ZipInfo("tree/" + path), payload, ZIP_DEFLATED)
    link(scratch, result)
print(digest(result.read_bytes()), len(output), len(applied))
