"""Compose an exact native-check overlay for the paid XLSX packet API."""
from hashlib import sha256
from pathlib import Path
import json
import os
import re
import sys
import tarfile
import tomllib

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
native_row_lookup = "--native-row-lookup" in sys.argv[2:]
native_readable = native_row_lookup or "--native-readable" in sys.argv[2:]
native_arrays = native_readable or "--native-arrays" in sys.argv[2:]
native_routing = native_arrays or "--native-routing" in sys.argv[2:]
native_tests = native_routing or "--native-tests" in sys.argv[2:]
retry = native_tests or "--retry" in sys.argv[2:]
fast = retry or "--fast" in sys.argv[2:]
stage = generated / ("pf" if fast and not retry else "pc")
root = Path(sys.argv[1])
workspace = root.parents[3]
entries = {}
bases = {}

def checksum(data):
    return sha256(data).hexdigest() if data is not None else None

def read(path):
    return path.read_bytes() if path.is_file() else None

def register(path, expected, data):
    if path in entries:
        assert checksum(entries[path]) == expected, path
    else:
        assert checksum(read(Path(path))) == expected, path
        bases[path] = expected
    assert data is not None, path
    entries[path] = data

packet_driver = generated / "pd"
driver_stage = json.loads((packet_driver / "stage.json").read_bytes())
assert not driver_stage["deletes"]
for path, base in driver_stage["bases"].items():
    register(path, base, read(packet_driver / "tree" / path))

receiving = generated / "pack-receiving"
for path, row in json.loads((receiving / "paths.json").read_bytes()).items():
    data = read(receiving / row["candidate"])
    assert checksum(data) == row["candidate"]
    if native_tests and path.endswith("/original-span-batch.rs"):
        counters = generated / "json-batch-count"
        counter = json.loads((counters / "paths.json").read_bytes())[path]
        assert checksum(data) == counter["base"]
        data = read(counters / counter["file"])
        assert checksum(data) == counter["candidate"]
    register(path, row["base"], data)

bitmap = generated / "bm"
bitmap_stage = json.loads((bitmap / "stage.json").read_bytes())
for path, base in bitmap_stage["bases"].items():
    if path.startswith("🧰") and "/🌱️value/📦️packages/" in path:
        register(path, base, read(bitmap / "tree" / path))

if retry:
    owned = generated / "json-owned-leaf"
    for path, row in json.loads((owned / "paths.json").read_bytes()).items():
        data = read(owned / row["file"])
        assert checksum(data) == row["candidate"]
        register(path, row["base"], data)

leaf = generated / "paste-coverage-access"
leaf_manifest = None
boundary = generated / "native-json/separate/row-layout/coverage-boundary"
coverage_overrides = {"packet_rectangle_count.rs": "packet-rectangle-count.rs", "coverage_prefix.rs": "coverage-prefix.rs"}
relative_route = generated / "paste-relative-routing"
route_inventory = json.loads((relative_route / "paths.json").read_bytes()) if native_routing else {}
array_route = generated / "paste-array-route"
array_paths = {"coordinator.rs", "cell_depot.rs", "array_assembler.rs", "array_item_stream.rs", "packet_consumer.rs", "🦀️.rs"}
for path, row in json.loads((leaf / "paths.json").read_bytes()).items():
    data = read(leaf / row["candidate"])
    destination = Path(path)
    if fast and destination.name in coverage_overrides:
        data = read(boundary / coverage_overrides[destination.name])
    if native_routing and destination.name in {"coordinator.rs", "packet_row_position.rs", "packet_rectangle_count.rs", "🦀️.rs"}:
        data = read(relative_route / route_inventory[path]["candidate"])
    if native_tests and destination.name == "cell_depot.rs":
        counters = generated / "json-batch-count"
        row = json.loads((counters / "paths.json").read_bytes())[destination.parents[2].joinpath(destination.name).as_posix()]
        assert checksum(data) == row["base"]
        data = read(counters / row["file"])
        assert checksum(data) == row["candidate"]
    if native_tests and destination.name == "packet_rows.rs":
        owned_rows = generated / "packet-untyped-row"
        row = json.loads((owned_rows / "paths.json").read_bytes())[destination.name]
        assert checksum(data) == row["base"]
        data = read(owned_rows / destination.name)
        assert checksum(data) == row["candidate"]
    if destination.suffix == ".rs":
        destination = destination.parents[2] / destination.name
    if destination.name == "Cargo.toml":
        assert leaf_manifest is None
        leaf_manifest = destination
        assert data.count(b'path = "') == 3
        data = data.replace('path = "🦀️.rs"'.encode(), 'path = "../../🦀️.rs"'.encode(), 1)
    if native_tests and destination.name == "Cargo.toml":
        model_dependency = b"semio-s-artifact-stdio-xlsx-base-model = { workspace = true }\n"
        assert data.count(model_dependency) == 1
        data = data.replace(model_dependency, b"", 1)
        dependencies = {
            "semio-framework-value-testing-admission": "🧪️testing/📥️admission",
            "semio-framework-value-testing-allocator": "🧪️testing/💾️allocator",
        }
        dev_block = "\n[dev-dependencies]\n"
        for name, owner in dependencies.items():
            package_path = Path("🧰️framework/🔨️modules/🌱️value") / owner / "📦️packages/🦀️rust"
            dependency_path = Path(os.path.relpath(package_path, destination.parent)).as_posix()
            assert (destination.parent / dependency_path / "Cargo.toml").resolve().is_file(), package_path
            dev_block += f'{name} = {{ path = "{dependency_path}" }}\n'
        dev_block += '\n[[test]]\nname = "native_packet_coverage"\npath = "../../🧪️tests/coverage.rs"\n'
        data += dev_block.encode()
    if native_arrays and destination.name in array_paths:
        assert data == read(array_route / ("base-" + destination.name)), destination
        data = read(array_route / destination.name)
    if native_readable and destination.name == "coordinator.rs":
        data = read(generated / "packet-readable" / destination.name)
    if native_row_lookup and destination.name in {"coordinator.rs", "🦀️.rs"}:
        lookup = generated / "packet-row-lookup-formatted"
        row = json.loads((lookup / "paths.json").read_bytes())[destination.name]
        assert checksum(read(array_route / destination.name)) == row["preimage_sha256"]
        data = read(lookup / destination.name)
        assert checksum(data) == row["formatted_sha256"]
    register(destination.as_posix(), None, data)
assert leaf_manifest is not None
if native_arrays:
    receipt_root = generated / "packet-readable" if native_readable else array_route
    register((leaf_manifest.parents[2] / "accepted-array.rs").as_posix(), None, read(receipt_root / "accepted-array.rs"))
if native_tests:
    tests = generated / "native-packet-coverage-test"
    for name in ("coverage.rs", "packet-coverage.json"):
        path = (leaf_manifest.parents[2] / "🧪️tests" / name).as_posix()
        fixture = name
        if name == "coverage.rs" and native_routing:
            fixture = "coverage-row-lookup.rs" if native_row_lookup else "coverage-array.rs" if native_arrays else "coverage-route.rs"
        register(path, None, read(tests / fixture))
package = tomllib.loads(entries[leaf_manifest.as_posix()].decode())["package"]
assert (leaf_manifest.parent / package["workspace"]).resolve() == workspace.resolve()

manifest_path = workspace / "Cargo.toml"
workspace_bytes = manifest_path.read_bytes()
relative = leaf_manifest.parent.relative_to(workspace).as_posix()
needle = '[workspace]\n'
manifest = workspace_bytes.decode()
member = f'    "{relative}",\n'
assert manifest.count(needle) == 1 and member not in manifest
original = tomllib.loads(manifest)
heading = re.compile(r'^members = \[\n', re.MULTILINE)
assert len(heading.findall(manifest)) == 1
manifest = heading.sub(lambda m: m.group() + member, manifest, count=1)
original["workspace"]["members"].insert(0, relative)
assert tomllib.loads(manifest) == original
register(manifest_path.as_posix(), checksum(workspace_bytes), manifest.encode())

lock_path = workspace / "Cargo.lock"
old_lock = lock_path.read_bytes()
text = old_lock.decode()
old_document = tomllib.loads(text)
nodes = old_document["package"]
head = re.compile(r'^\[\[package\]\]\nname = "([^"]+)"\n', re.MULTILINE)
positions = list(head.finditer(text))
assert [n["name"] for n in nodes] == [m.group(1) for m in positions]
receiver = "semio-framework-pack-json-original-receiving"
facade = "semio-framework-pack-json"
value = "semio-framework-value"
leaf_name = package["name"]
changes = {facade: receiver, value: "semio-framework-value-native-clone-engine"}

def dependency_lines(dependencies):
    return "".join(f' "{name}",\n' for name in dependencies)

def single(name):
    selected = [n for n in nodes if n["name"] == name]
    assert len(selected) == 1, (name, selected)
    return selected[0]

def new_node(name, version, dependencies):
    for dep in dependencies:
        single(dep)
    return dict(name=name, version=version, dependencies=sorted(dependencies))

receiving_manifest = next(data for path, data in entries.items()
    if "/🧳️receiving/" in path and path.endswith("Cargo.toml"))
leaf_data = tomllib.loads(entries[leaf_manifest.as_posix()].decode())
leaf_dependencies = leaf_data["dependencies"].keys() | leaf_data.get("dev-dependencies", {}).keys()
receiver_data = tomllib.loads(receiving_manifest.decode())
receiving_dependencies = receiver_data["dependencies"]
expected_new = [new_node(receiver, receiver_data["package"]["version"], receiving_dependencies),
    new_node(leaf_name, single("semio-s-artifact-stdio-xlsx-base")["version"], leaf_dependencies)]

edits = []
for owner, dependency in changes.items():
    node = single(owner)
    index = nodes.index(node)
    assert dependency not in node["dependencies"]
    start, stop = positions[index].start(), positions[index + 1].start()
    current = text[start:stop]
    old = dependency_lines(node["dependencies"])
    assert current.count(old) == 1
    node["dependencies"] = sorted(node["dependencies"] + [dependency])
    edits.append((start, stop, current.replace(old, dependency_lines(node["dependencies"]))))
for node in expected_new:
    assert not any(n["name"] == node["name"] for n in nodes)
    anchor = next(m.start() for m in positions if m.group(1) > node["name"])
    body = (f'[[package]]\nname = "{node["name"]}"\nversion = "{node["version"]}"\ndependencies = [\n'
        + dependency_lines(node["dependencies"]) + "]\n\n")
    edits.append((anchor, anchor, body))
for start, stop, replacement in reversed(sorted(edits)):
    text = text[:start] + replacement + text[stop:]
nodes.extend(expected_new)
nodes.sort(key=lambda node: node["name"])
assert tomllib.loads(text) == old_document
register(lock_path.as_posix(), checksum(old_lock), text.encode())

assert all(checksum(read(Path(path))) == base for path, base in bases.items())
previous = {}
if retry:
    precheck = generated / "packet-coverage-native-precheck.tar.gz"
    assert checksum(precheck.read_bytes()) == "2d8150d5f4396a69ee2494a3c406e5df61e985b83ce6a6f0da694a01fb9a03b1"
    with tarfile.open(precheck) as archive:
        previous = json.load(archive.extractfile("inputs.json"))
    if native_tests:
        previous.update(json.loads((generated / "packet-coverage-retry-inputs.json").read_bytes()))
    if native_routing:
        verified = generated / "packet-coverage-tests-stage.tar.gz"
        assert checksum(verified.read_bytes()) == "4f4e4ff2129f847966fd05ea948ab96d0d7eff99651dd76e98abdad72cb38b3f"
        with tarfile.open(verified) as archive:
            previous.update(json.load(archive.extractfile("inputs.json")))
    if native_arrays:
        verified = generated / "packet-coverage-route-stage.tar.gz"
        assert checksum(verified.read_bytes()) == "62f26b39c3eefc02b6009137ecea5b84c42d7671deeebad369db3d8153019baa"
        with tarfile.open(verified) as archive:
            previous.update(json.load(archive.extractfile("inputs.json")))
    if native_arrays:
        verified = generated / "packet-coverage-array-precheck.tar.gz"
        if verified.is_file():
            assert checksum(verified.read_bytes()) == "7115c3cd3bf0fd2ae58450bf8f7da3aa97e7b6248ceccf3543429deae94d109e"
            with tarfile.open(verified) as archive:
                previous.update(json.load(archive.extractfile("inputs.json")))
    if native_readable:
        verified = generated / "packet-coverage-array-stage.tar.gz"
        assert checksum(verified.read_bytes()) == "005a63ea322000dec00108c114ba62a97eace8d5f2440ffc693aefb1510d0d38"
        with tarfile.open(verified) as archive:
            previous.update(json.load(archive.extractfile("inputs.json")))
    if native_row_lookup:
        verified = generated / "packet-coverage-verified-stage.tar.gz"
        assert checksum(verified.read_bytes()) == "0398b721f729d9e5b8c7519635fc035a49bfd754328737301c1eeb97755dfb19"
        with tarfile.open(verified) as archive:
            previous.update(json.load(archive.extractfile("inputs.json")))
    for path, row in previous.items():
        assert path in entries and row["base"] == bases[path]
output = {}
assert all(len(str((stage / "tree" / path).resolve())) <= 256 for path in entries)
for path, data in entries.items():
    target = stage / "tree" / path
    assert len(str(target.resolve())) <= 256, target
    old = checksum(read(target))
    assert old is None or old in (checksum(data), previous.get(path, {}).get("candidate")), target
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    output[path] = {"base": bases[path], "candidate": checksum(data)}
description = dict(version=1, id=stage.name, lane="agent",
    title="Verify Paid XLSX Packet Coverage", bases=bases, deletes=[])
stage.mkdir(exist_ok=True)
(stage / "stage.json").write_text(json.dumps(description, ensure_ascii=False, indent=2) + "\n")
(generated / ("packet-row-lookup-native-inputs.json" if native_row_lookup else "packet-coverage-readable-inputs.json" if native_readable else "packet-coverage-array-inputs.json" if native_arrays else "packet-coverage-route-inputs.json" if native_routing else "packet-coverage-test-inputs.json" if native_tests else "packet-coverage-retry-inputs.json" if retry else "packet-coverage-fast-inputs.json" if fast else "packet-coverage-native-inputs.json")).write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n")
assert all(checksum(read(Path(path))) == base for path, base in bases.items())
print(f"{len(entries)} source-locked paths ready in {stage}")
print(f"manifest {manifest_path}; leaf {leaf_manifest}")
