"""📦 Combine independent exact-download transport changes after checking both source lineages."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = sys.argv[3] if len(sys.argv) > 3 else "wgpu-typed-download-transport-guarded-dec13"
assert Path(name).name == name
common_path = generated / "wgpu-mounted-draw-scene-identity-batched-dec13.zip"
guest_path = generated / "wgpu-typed-download-actor-funds-dec13.zip"
host_name = sys.argv[2]
assert Path(host_name).name == host_name
host_path = generated / host_name
common_hash = "0881b35f31edb3d63023274a712eb025361df3e5d563ddb2ac271d1e42ced6b5"
guest_hash = "178b7bf440a90ce6a21c5cd81add4c8a483676c85ecc2cdbe48d2b7e2b3eb334"
host_hash = sys.argv[1]
assert len(host_hash) == 64

def digest(data):
    return sha256(data).hexdigest()

def coordinator_basis(path, manifests):
    values = {manifest["bases"][path] for manifest in manifests if path in manifest["bases"]}
    assert len(values) == 1, (path, values)
    return values.pop()

def stable_source(data, path):
    if not path.endswith("🏃️runtime/🧰️ops/🎞️media/🦀️.rs"):
        return data
    text = data.decode()
    for kind in ("TypedDownloadRead", "TypedDownloadRetirement"):
        old = '''    let cell = runtime_instance_cell(runtime, origin.receiver)?;
    let mut instance = cell.host_instance().ok_or_else(|| plugin_internal_fault("typed download original instance is busy or poisoned"))?;'''
        assert old in text
        new = f"""    let cell = match runtime.instances.try_borrow() {{
        Ok(instances) => instances.get(origin.receiver).cloned(),
        Err(_) => return Ok({kind}::Pending),
    }};
    let Some(cell) = cell else {{ return Ok({kind}::Unknown); }};
    let Some(mut instance) = cell.host_instance() else {{ return Ok({kind}::Pending); }};"""
        text = text.replace(old, new, 1)
    return text.encode()

for archive, expected in ((common_path, common_hash), (guest_path, guest_hash), (host_path, host_hash)):
    assert digest(archive.read_bytes()) == expected, archive.name
with ZipFile(common_path) as common, ZipFile(guest_path) as guest, ZipFile(host_path) as host:
    common_manifest, guest_manifest, host_manifest = [
        json.loads(source.read("stage.json")) for source in (common, guest, host)
    ]
    for archive, manifest in ((common, common_manifest), (guest, guest_manifest), (host, host_manifest)):
        entries = [path.removeprefix("tree/") for path in archive.namelist() if path.startswith("tree/")]
        assert len(entries) == len(set(entries))
        assert set(entries) == set(manifest["outputs"]), ("unmanifested archive content", archive.filename)
        for path, checksum in manifest["outputs"].items():
            assert digest(archive.read("tree/" + path)) == checksum, (archive.filename, path)
    baseline = common_manifest["outputs"]
    assert baseline.keys() <= guest_manifest["outputs"].keys() and baseline.keys() <= host_manifest["outputs"].keys()
    assert any(baseline.get(path) != value for path, value in host_manifest["outputs"].items()), "host checkpoint contains no verified change"
    bases = {}
    outputs = {}
    payloads = {}
    for path in sorted(guest_manifest["outputs"].keys() | host_manifest["outputs"].keys()):
        guest_value = guest_manifest["outputs"].get(path)
        host_value = host_manifest["outputs"].get(path)
        baseline_value = baseline.get(path)
        bases[path] = coordinator_basis(path, (common_manifest, guest_manifest, host_manifest))
        changed = [(archive, value) for archive, value in ((guest, guest_value), (host, host_value))
                   if value is not None and value != baseline_value]
        if changed:
            assert len({value for _, value in changed}) == 1, (path, guest_value, host_value)
            archive, value = changed[0]
        else:
            assert baseline_value is not None and guest_value == host_value == baseline_value, path
            archive, value = common, baseline_value
        data = archive.read("tree/" + path)
        assert digest(data) == value, path
        payloads[path] = stable_source(data, path)
        outputs[path] = digest(payloads[path])
    final = {
        **guest_manifest,
        "id": name,
        "parent": {"name": guest_path.name, "sha256": guest_hash},
        "host_overlay": {"name": host_path.name, "sha256": host_hash},
        "bases": bases,
        "outputs": outputs,
    }
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path, data in payloads.items():
            archive.writestr(ZipInfo("tree/" + path), data, compress_type=ZIP_DEFLATED)
print(digest(result.read_bytes()), len(outputs), sum(baseline.get(path) != value for path, value in outputs.items()))
