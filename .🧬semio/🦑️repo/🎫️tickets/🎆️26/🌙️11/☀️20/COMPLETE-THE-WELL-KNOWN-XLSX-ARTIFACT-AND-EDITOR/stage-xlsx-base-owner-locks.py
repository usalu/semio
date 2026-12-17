"""Stage exact base XLSX lock graph deltas after composing its package owners."""
from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json
import re
import sys
import tarfile
import tomllib

ticket = Path(sys.argv[1])
standard = Path(sys.argv[2])
variant = sys.argv[3]
inventory = Path(sys.argv[4])
base_crate = "semio-s-artifact-stdio-xlsx-base"
workspace_lock = (standard.parents[3] / "Cargo.lock").as_posix()
stage = ticket / "🗑️generated/xlsx-base-owners" / variant
paths = json.loads((stage / "paths.json").read_text())
leaves = {}
for path, row in paths.items():
    if row["base"] is None and path.endswith("Cargo.toml"):
        manifest = tomllib.loads((stage / row["candidate"]).read_text())
        key = manifest["package"]["name"]
        leaves[key] = {"normal": set(manifest["dependencies"]), "dev": set(manifest.get("dev-dependencies", {}))}
assert leaves
head = re.compile(r'^\[\[package\]\]\nname = "([^"]+)"\n', re.MULTILINE)

def names(packages):
    return [item["name"] for item in packages]

def matching_ids(owner, graph, needed):
    result = {line.split(" ", 1)[0]: line for line in owner["dependencies"]}
    for name in sorted(needed - result.keys()):
        existing = [pkg for pkg in graph if pkg["name"] == name]
        if len(existing) == 1:
            result[name] = name
    return result

def render(payload):
    return "".join(f' "{line}",\n' for line in payload)

def rebuild(text, path):
    before = tomllib.loads(text)
    graph = before["package"]
    headings = list(head.finditer(text))
    assert names(graph) == [m.group(1) for m in headings]
    owners = [index for index, row in enumerate(graph) if row["name"] == base_crate and "source" not in row]
    if len(owners) != 1:
        return None, f"Ambiguous Base instance ({len(owners)})"
    index, = owners
    owner = graph[index]
    for name in leaves:
        if name in names(graph):
            return None, f"Already resolves {name}"
    needs = {name: scopes["normal"] | (scopes["dev"] if path == workspace_lock else set())
             for name, scopes in leaves.items()}
    dependencies = set().union(*needs.values())
    resolved = matching_ids(owner, graph, dependencies)
    if not dependencies <= resolved.keys():
        return None, "Independent dependency reconciliation required: " + ", ".join(sorted(dependencies - resolved.keys()))
    owner_additions = sorted(owner["dependencies"] + list(leaves))
    start, stop = headings[index].start(), headings[index + 1].start()
    current = text[start:stop]
    old = render(owner["dependencies"])
    assert current.count(old) == 1
    edits = [(start, stop, current.replace(old, render(owner_additions)))]
    owner["dependencies"] = owner_additions
    expected_new = []
    for name in sorted(leaves):
        deps = sorted(resolved[dependency] for dependency in needs[name])
        new_body = f'[[package]]\nname = "{name}"\nversion = "{owner["version"]}"\ndependencies = [\n' + render(deps) + "]\n\n"
        cursor = next(index for index, entry in enumerate(headings) if entry.group(1) > name)
        edits.append((headings[cursor].start(), headings[cursor].start(), new_body))
        expected_new.append({"name": name, "version": owner["version"], "dependencies": deps})
    for start, stop, replacement in reversed(sorted(edits)):
        text = text[:start] + replacement + text[stop:]
    graph.extend(expected_new)
    graph.sort(key=lambda package: package["name"])
    assert tomllib.loads(text) == before
    return text, None

records = json.loads(inventory.read_text())
if len(sys.argv) > 5 and sys.argv[5] == "peer-inputs":
    archive_path = inventory.parent / records["archive"]
    archive = tarfile.open(archive_path)
    assert sha256(archive_path.read_bytes()).hexdigest() == records["archive_sha256"]
    checked = {}
    for record in records["rows"]:
        file = record["path"]
        if not file.endswith("Cargo.lock"):
            continue
        peer = record["peer"]
        member = peer["sha256"]
        payload = archive.extractfile(member).read()
        assert sha256(payload).hexdigest() == member and len(payload) == peer["bytes"], file
        _, problem = rebuild(payload.decode(), file)
        checked[file] = {"base": member, "dependency_records_available": problem is None, "problem": problem}
    archive.close()
    (stage / "peer-lock-inputs.json").write_text(json.dumps(checked, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"available": sum(row["dependency_records_available"] for row in checked.values()),
        "blocked": {path: row["problem"] for path, row in checked.items() if row["problem"]}}, ensure_ascii=False))
    sys.exit(0)
if isinstance(records, dict):
    records = records.get("rows", list(records))
patch = []
receipts = {}
for record in records:
    file = record if isinstance(record, str) else record["path"]
    if not file.endswith("Cargo.lock"):
        continue
    source = Path(file)
    original = source.read_bytes()
    base = sha256(original).hexdigest()
    if isinstance(record, dict):
        assert base == record["local"], f"Local lock changed: {file}"
    changed, error = rebuild(original.decode(), file)
    if changed is None:
        receipts[file] = {"base": base, "problem": error}
        continue
    candidate = sha256(changed.encode()).hexdigest()
    delta = "".join(unified_diff(original.decode().splitlines(keepends=True),
        changed.splitlines(keepends=True), "a/" + file, "b/" + file))
    receipts[file] = {"base": base, "candidate": candidate, "patch": sha256(delta.encode()).hexdigest()}
    patch.append(delta)
    (stage / base).write_bytes(original)
    (stage / candidate).write_text(changed)
(stage / "locks.patch").write_text("".join(patch))
(stage / "locks.json").write_text(json.dumps(receipts, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"staged": len(patch), "total": len(receipts),
    "deferred": {path: value["problem"] for path, value in receipts.items() if "problem" in value}}, ensure_ascii=False))
