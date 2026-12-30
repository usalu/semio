"""🧪 Produce a guarded local-package lock candidate for Cargo verification."""
import collections
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path


BLOCK_EDGES = {
    ("semio-s-artifact-block-3d-editor", "semio-framework-replication-mutation"),
    ("semio-s-artifact-block-3d-editor-commands", "semio-framework-replication-mutation"),
    ("semio-s-artifact-block-3d-editor-commands", "semio-framework-job"),
    ("semio-s-artifact-block-5d-editor", "semio-s-plugin-block-hubs"),
}
DIGEST = "6ec46ff430346dec5a9d441d0a0de886dc5034e3f985bd9d841b1a8f5589c311"
PACKAGE = re.compile(r"(?m)^\[\[package\]\]\n")
TRAILER = re.compile(r"(?m)^\[\[(?!package\]\])")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def projection(root):
    helper = Path(__file__).with_name("cad-lock-features-dec29.py")
    source = helper.read_text()
    original = "seen_features, witnesses = {}, set()"
    edge = "            if dependency not in actual:"
    guard = 'manifest, workspace = (helpers[key] for key in ("manifest", "workspace"))'
    assert all(source.count(marker) == 1 for marker in (original, edge, guard))
    source = source.replace(original, "seen_features, witnesses, selected = {}, set(), defaultdict(set)")
    source = source.replace(edge, "            selected[package].add(dependency)\n" + edge)
    statement = 'print(json.dumps({"packages": len(seen_features), "missing": sorted(witnesses)}, ensure_ascii=False))'
    assert source.count(statement) == 1
    source = source.replace(statement, "")
    guarded = """workspace = helpers["workspace"]
raw = {}
def manifest(path):
    if path not in raw:
        data = path.read_bytes()
        raw[path] = (sha(data), toml.loads(data.decode()))
    return raw[path][1]
workspace.__wrapped__.__globals__["manifest"] = manifest"""
    source = source.replace(guard, guarded)
    inherited = "                    inherited = workspace_deps.get(alias, {})"
    assert source.count(inherited) == 1
    source = source.replace(inherited, "                    assert alias in workspace_deps, (str(path), alias)\n"
                           "                    inherited = workspace_deps[alias]")
    data = {"__file__": str(helper), "sha": digest, "toml": tomllib}
    sys.argv = [str(helper), str(root)]
    exec(compile(source, str(helper), "exec"), data)
    return data


def identity(row):
    return row["name"], row["version"], row.get("source")


def split_lock(content):
    data = tomllib.loads(content)
    blocks = list(PACKAGE.finditer(content))
    assert len(data["package"]) == len(blocks)
    tail = TRAILER.search(content, blocks[-1].end())
    end = tail.start() if tail else len(content)
    runs = zip(blocks, [*(match.start() for match in blocks[1:]), end], data["package"])
    return content[:blocks[0].start()], {identity(row): content[begin.start():stop]
                                         for begin, stop, row in runs}, content[end:]


def dependency_target(ref, names):
    fields = ref.split(" ", 2)
    possibilities = names[fields[0]]
    if len(fields) > 1:
        possibilities = [candidate for candidate in possibilities if candidate[1] == fields[1]]
    if len(fields) == 3:
        possibilities = [candidate for candidate in possibilities if candidate[2] == fields[2][1:-1]]
    assert len(possibilities) == 1, (ref, possibilities)
    return possibilities[0]


def reachable(rows, members):
    names = collections.defaultdict(list)
    for key in rows:
        names[key[0]].append(key)
    queue = collections.deque(members)
    seen = set()
    while queue:
        key = queue.popleft()
        if key in seen:
            continue
        seen.add(key)
        for ref in rows[key].get("dependencies", ()):
            queue.append(dependency_target(ref, names))
    return seen


def dependency_key(ref):
    fields = ref.split(" ", 2)
    return fields[0], fields[1] if len(fields) > 1 else "", fields[2] if len(fields) > 2 else ""


def render_local(row):
    text = f"[[package]]\nname = {json.dumps(row['name'])}\nversion = {json.dumps(row['version'])}\n"
    if row.get("dependencies"):
        entries = "".join(f" {json.dumps(dep)},\n" for dep in row["dependencies"])
        text += "dependencies = [\n" + entries + "]\n"
    return text + "\n"


def candidate(root, destination, evidence):
    path = root / "Cargo.lock"
    original = path.read_bytes()
    assert digest(original) == DIGEST
    before = tomllib.loads(original.decode())
    prefix, blocks, tail = split_lock(original.decode())
    state = projection(root)
    manifest, workspace = state["manifest"], state["workspace"]
    active = {manifest(p)["package"]["name"]: p for p in state["seen_features"]}
    assert len(active) == len(state["seen_features"])
    expected = state["selected"]
    old = state["locked"]
    affected = set(old) ^ set(active)
    assert all("norm" in name for name in affected), sorted(affected)
    local = {}
    for name, file in active.items():
        package = manifest(file)["package"]
        version = package["version"]
        if isinstance(version, dict):
            assert version == {"workspace": True}
            version = manifest(workspace(file))["workspace"]["package"]["version"]
        local[name] = (name, version, None)
        assert name not in old or version == old[name]["version"], (name, version)
    rows = {identity(row): row for row in before["package"] if "source" in row}
    names = collections.defaultdict(list)
    for key in (*rows.keys(), *local.values()):
        names[key[0]].append(key)
    changed = {}
    for name in sorted(active):
        former = old.get(name, {})
        former_refs = {ref.split()[0] for ref in former.get("dependencies", ())}
        removed, added = former_refs - expected[name], expected[name] - former_refs
        if name in old and not removed and not added:
            rows[local[name]] = former
            continue
        assert "norm" in name or (not removed and all((name, dep) in BLOCK_EDGES for dep in added)), (
            name, removed, added)
        raw = [ref for ref in former.get("dependencies", ()) if ref.split()[0] not in removed]
        for dep in sorted(added):
            target = dependency_target(dep, names)
            assert target[2] is None or dep in ("serde", "serde_json"), (name, dep, target)
            raw.append(dep)
        key = local[name]
        rows[key] = {"name": name, "version": key[1]}
        if raw:
            rows[key]["dependencies"] = sorted(raw, key=dependency_key)
        changed[key] = render_local(rows[key])
    members = [local[manifest(p)["package"]["name"]] for p in state["members"]]
    seen = reachable(rows, members)
    assert set(rows) == seen, sorted(set(rows) - seen)[:25]
    assert all(digest(file.read_bytes()) == item[0] for file, item in state["raw"].items())
    assert path.read_bytes() == original
    native_order = list(blocks)
    new = collections.defaultdict(list)
    retained = [key for key in native_order if key in rows]
    for key in sorted(set(rows) - set(blocks)):
        assert len(names[key[0]]) == 1
        new[key[0]].append(key)
    output = [prefix]
    pending = iter(sorted(new))
    following = next(pending, None)
    for key in retained:
        while following is not None and following < key[0]:
            output.extend(changed[item] for item in new[following])
            following = next(pending, None)
        output.append(changed[key] if key in changed else blocks[key])
    while following is not None:
        output.extend(changed[item] for item in new[following])
        following = next(pending, None)
    candidate_text = "".join(output) + tail
    verified = tomllib.loads(candidate_text)
    assert {identity(row): row for row in verified["package"]} == rows
    assert {k: v for k, v in verified.items() if k != "package"} == {
        k: v for k, v in before.items() if k != "package"}
    result = {"sha256": digest(candidate_text.encode()), "registry": sum(key[2] is not None for key in rows),
              "local": len(local), "added": sorted(set(active) - set(old)),
              "removed": sorted(set(old) - set(active)), "rewritten": len(changed),
              "inputs": {str(file.relative_to(root.parent)): item[0] for file, item in state["raw"].items()}}
    with destination.open("x") as handle:
        handle.write(candidate_text)
    with evidence.open("x") as handle:
        json.dump(result, handle, ensure_ascii=False, indent=2)
        handle.write("\n")
    print(json.dumps({key: value for key, value in result.items() if key != "inputs"}, ensure_ascii=False))


if __name__ == "__main__":
    root, destination, evidence = map(Path, sys.argv[1:])
    candidate(root.resolve(), destination, evidence)
