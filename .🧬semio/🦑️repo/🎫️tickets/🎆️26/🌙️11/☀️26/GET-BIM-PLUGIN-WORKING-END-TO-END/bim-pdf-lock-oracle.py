from collections import Counter, defaultdict
from pathlib import Path
import argparse
import hashlib
import re
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("workspace")
parser.add_argument("input_lock")
parser.add_argument("staged_lock")
parser.add_argument("--render", action="store_true")
args = parser.parse_args()
workspace = Path(args.workspace)
input_lock = Path(args.input_lock)
staged_lock = Path(args.staged_lock)
old = "semio-s-artifact-stdio-pdf"
new = old + "-schema-4"
owners = {
    "semio-s-artifact-bim-model-families-tests",
    "semio-s-artifact-bim-model-sheets",
    "semio-s-artifact-bim-model-tests-5",
}
source = input_lock.read_text()
package_blocks = re.split(r"(?m)(?=^\[\[package\]\]$)", source)
head, *blocks = package_blocks
assert len(blocks) > 10
packages = tomllib.loads(source)["package"]
assert len(packages) == len(blocks)
assert not (set(tomllib.loads(source)) - {"version", "package"})

def key(package):
    return package["name"], package["version"], package.get("source")

by_name = defaultdict(list)
for package in packages:
    by_name[package["name"]].append(key(package))

def resolve(dependency):
    name, _, suffix = dependency.partition(" ")
    matches = [
        item for item in by_name[name]
        if not suffix or suffix == item[1] or suffix == f"{item[1]} ({item[2]})"
    ]
    assert len(matches) == 1, (dependency, matches)
    return matches[0]

by_key = {key(package): package for package in packages}
assert len(by_key) == len(packages)
edges = {
    key(package): [resolve(dependency) for dependency in package.get("dependencies", [])]
    for package in packages
}
first = resolve(old)
second = resolve(new)
assert {item[0] for item, children in edges.items() if first in children} == owners
members = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["members"]
member_names = {
    member: tomllib.loads((workspace / member / "Cargo.toml").read_text())["package"]["name"]
    for member in members
}
roots = {resolve(name) for name in member_names.values()}
assert roots and first not in roots
staged_workspace = staged_lock.parent
assert set(owners) == set(member_names.values()) & owners
dependency = "dependencies"
old_workspace = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]
new_workspace = tomllib.loads((staged_workspace / "Cargo.toml").read_text())["workspace"]
dependency_added = new_workspace[dependency][new]
assert set(old_workspace[dependency]) - {old} == set(new_workspace[dependency]) - {new}
assert all(value == new_workspace[dependency][name] for name, value in old_workspace[dependency].items() if name != old)
assert tomllib.loads((workspace / dependency_added["path"] / "Cargo.toml").read_text())["package"]["name"] == new
for member, name in member_names.items():
    if name not in owners:
        continue
    before = (workspace / member / "Cargo.toml").read_text()
    after = (staged_workspace / member / "Cargo.toml").read_text()
    assert after == before.replace(old, new), name


def reachable(roots):
    visited = set()
    pending = list(roots)
    while pending:
        node = pending.pop()
        if node in visited:
            continue
        visited.add(node)
        pending.extend(edges[node])
    return visited

all_before = reachable(roots)
assert all_before == set(by_key), sorted(set(by_key) - all_before)
for item in roots:
    if item[0] in owners:
        assert first in edges[item]
        edges[item] = [second if dep == first else dep for dep in edges[item]]
used = reachable(roots)
assert second in used and first not in used
removed = all_before - used
counts = Counter(item[0] for item in used)

def encoded(item):
    name, version, source = item
    if counts[name] == 1:
        return name
    peers = [other for other in by_name[name] if other in used and other[1] == version]
    return f"{name} {version}" if len(peers) == 1 else f"{name} {version} ({source})"

rendered = [head]
for package, block in zip(packages, blocks):
    item = key(package)
    if item not in used:
        continue
    before = package.get("dependencies", [])
    after = [encoded(dep) for dep in edges[item]]
    if before != after:
        needle = "dependencies = [\n" + "".join(f' "{dep}",\n' for dep in before) + "]"
        replacement = "dependencies = [\n" + "".join(f' "{dep}",\n' for dep in after) + "]"
        assert block.count(needle) == 1, item
        block = block.replace(needle, replacement)
    rendered.append(block)
result = "".join(rendered).rstrip() + "\n"
assert len(tomllib.loads(result)["package"]) == len(used)
if args.render:
    stage = next(parent for parent in staged_lock.parents if (parent / "stage.json").exists())
    current = staged_lock.read_bytes()
    assert (stage / "base" / hashlib.sha256(current).hexdigest()).read_bytes() == current
    staged_lock.write_text(result)
assert staged_lock.read_text() == result
print(f"{len(roots)} workspace packages, {len(used)} locked packages, removed {len(removed)} facade-only packages")
print(hashlib.sha256(result.encode()).hexdigest())
print("Removed:", ", ".join(sorted(item[0] for item in removed)))
