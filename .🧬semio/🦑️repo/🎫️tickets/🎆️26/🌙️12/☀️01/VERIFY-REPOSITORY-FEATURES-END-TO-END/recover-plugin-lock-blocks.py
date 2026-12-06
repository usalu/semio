from pathlib import Path
import re
import subprocess
import sys
import traceback
import tomllib

SNAPSHOT = Path(".cache/s/f92ce0c9edcf")
ROOT = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["dependencies"]
PLUGIN = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
GUEST = "semio-plugin-guest-contract"
ABI = "semio-plugin-abi"
BLOCK = re.compile(r"(?m)(?=^\[\[package\]\]\r?$)")
DEPS = re.compile(r"(?m)^dependencies = \[\n(?:^ [^\n]*\n)*^\]")

def package_id(pkg):
    return pkg["name"], pkg["version"], pkg.get("source", "")

def unpack(raw):
    parts = BLOCK.split(raw)
    packages = tomllib.loads(raw)["package"]
    assert len(parts) == len(packages) + 1
    ids = [package_id(pkg) for pkg in packages]
    assert len(set(ids)) == len(ids)
    return parts[0], ids, dict(zip(ids, parts[1:])), dict(zip(ids, packages))

def owner_dependencies():
    owners = {}
    for manifest in PLUGIN.glob("**/Cargo.toml"):
        package = tomllib.loads(manifest.read_text())
        name = package["package"]["name"]
        if name not in {GUEST, ABI}:
            continue
        owners[name] = {
            dependency.get("package", ROOT.get(key, {}).get("package", key) if dependency.get("workspace") else key)
            if isinstance(dependency, dict) else key
            for key, dependency in package["dependencies"].items()
        }
    assert set(owners) == {GUEST, ABI}
    return owners

def rewrite_package(raw, entry, expected):
    old_rows = {row.split()[0]: row for row in entry["dependencies"]}
    rows = sorted(old_rows.get(name, name) for name in expected)
    replacement = "dependencies = [\n" + "".join(f' "{row}",\n' for row in rows) + "]"
    revised, count = DEPS.subn(lambda match: replacement, raw)
    assert count == 1
    return revised

def prepare_recovery(path, dependencies):
    live = path.read_bytes().decode()
    source = (SNAPSHOT / path).read_bytes().decode()
    preamble, live_ids, live_blocks, live_packages = unpack(live)
    _, sealed_ids, sealed_blocks, sealed_packages = unpack(source)
    abi = next(key for key in live_ids if key[0] == ABI)
    guest = next(key for key in sealed_ids if key[0] == GUEST)
    lost = [key for key in sealed_ids if key not in live_blocks]
    if guest in live_blocks and len(live_ids) >= len(sealed_ids):
        live_names = {key[0] for key in live_ids}
        if all(key[0] in live_names for key in sealed_ids):
            return live, live, 0
    assert guest in lost, path
    start = sealed_ids.index(abi) + 1
    stop = start + len(lost)
    assert lost == sealed_ids[start:stop], path
    position = live_ids.index(abi) + 1
    assert live_ids[position:] == sealed_ids[stop:], path

    recovered = dict(sealed_blocks)
    recovered.update(live_blocks)
    for key in (abi, guest):
        row = live_packages.get(key, sealed_packages[key])
        recovered[key] = rewrite_package(recovered[key], row, dependencies[key[0]])
    if position == len(live_ids):
        recovered[abi] = recovered[abi].rstrip("\n") + "\n\n"
    order = live_ids[:position] + lost + live_ids[position:]
    revised = preamble + "".join(recovered[key] for key in order)
    _, revised_ids, revised_blocks, entries = unpack(revised)
    assert order == revised_ids, path
    assert all(revised_blocks[key] == live_blocks[key] for key in live_ids if key != abi), path
    assert all(revised_blocks[key] == sealed_blocks[key] for key in lost if key != guest), path
    for key in (abi, guest):
        assert {value.split()[0] for value in entries[key]["dependencies"]} == dependencies[key[0]], path
    return live, revised, len(lost)

owners = owner_dependencies()
paths = subprocess.check_output(
    ["rg", "-l", "-F", f'name = "{ABI}"', "--glob", "Cargo.lock", "--glob", "!.cache/**", "."],
    text=True,
)
plans = []
issues = []
for pathname in sorted(paths.splitlines()):
    path = Path(pathname)
    if path == Path("Cargo.lock"):
        continue
    try:
        plans.append((path, *prepare_recovery(path, owners)))
    except (AssertionError, OSError, StopIteration, ValueError) as error:
        issues.append((str(path), type(error).__name__, traceback.extract_tb(error.__traceback__)[-1].lineno))
print(f"{len(plans)} validated recovery plans, {sum(row[3] for row in plans)} missing blocks")
for issue in issues[:20]:
    print(issue)
assert not issues and len(plans) == 176
if sys.argv[1:] == ["--apply"]:
    repaired = 0
    for path, live, revised, _ in plans:
        if path.read_bytes().decode() != live:
            live, revised, _ = prepare_recovery(path, owners)
        if revised != live:
            assert path.read_bytes().decode() == live, path
            path.write_bytes(revised.encode())
            repaired += 1
    print(f"Recovered {repaired} files; {len(plans) - repaired} already complete")
