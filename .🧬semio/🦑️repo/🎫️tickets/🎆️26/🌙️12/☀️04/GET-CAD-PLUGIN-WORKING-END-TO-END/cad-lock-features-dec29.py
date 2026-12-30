"""🔗 Identify required optional path edges missing from a CAD lock."""
import json
import sys
from collections import defaultdict, deque
from pathlib import Path
from runpy import run_path


helpers = run_path(str(Path(__file__).with_name("cad-lock-edges-dec29.py")))
manifest, workspace = (helpers[key] for key in ("manifest", "workspace"))
root = Path(sys.argv[1]).resolve()
locked = {entry["name"]: entry for entry in manifest(root / "Cargo.lock")["package"] if "source" not in entry}
members = {
    (root / member / "Cargo.toml").resolve()
    for member in manifest(root / "Cargo.toml")["workspace"]["members"]
}


def describe(path):
    record = manifest(path)
    owner = workspace(path)
    workspace_deps = manifest(owner).get("workspace", {}).get("dependencies", {})
    declarations = defaultdict(list)
    for group in (record, *record.get("target", {}).values()):
        for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
            if kind == "dev-dependencies" and path not in members:
                continue
            for alias, spec in group.get(kind, {}).items():
                spec = spec if isinstance(spec, dict) else {"version": spec}
                base = path.parent
                if spec.get("workspace"):
                    inherited = workspace_deps.get(alias, {})
                    inherited = inherited if isinstance(inherited, dict) else {"version": inherited}
                    features = [*inherited.get("features", []), *spec.get("features", [])]
                    spec = inherited | spec | {"features": features}
                    base = owner.parent
                target = (base / spec["path"] / "Cargo.toml").resolve() if "path" in spec else None
                dependency = spec.get("package", alias)
                if target and target.is_file():
                    dependency = manifest(target).get("package", {}).get("name", dependency)
                declarations[alias].append((target, dependency, spec))
    return record.get("features", {}), declarations


seen_features, witnesses = {}, set()
queue = deque((path, set(manifest(path).get("features", {})) | {"default"}) for path in sorted(members))
while queue:
    path, requested = queue.popleft()
    if path in seen_features and requested <= seen_features[path]:
        continue
    requested |= seen_features.setdefault(path, set())
    seen_features[path] = requested
    package = manifest(path)["package"]["name"]
    feature_map, declarations = describe(path)
    implicit_suppressed = {f[4:] for values in feature_map.values() for f in values if f.startswith("dep:")}
    active_aliases = {alias for alias, specs in declarations.items() if any(not s.get("optional") for _, _, s in specs)}
    if path in members:
        active_aliases.update(alias for alias in declarations if alias not in implicit_suppressed)
    child_features, conditional = defaultdict(set), defaultdict(set)
    work, done = deque(requested), set()
    while work:
        feature = work.popleft()
        if feature in done:
            continue
        done.add(feature)
        if feature.startswith("dep:"):
            active_aliases.add(feature[4:])
        elif "/" in feature:
            alias, refined = feature.split("/", 1)
            if alias.endswith("?"):
                conditional[alias[:-1]].add(refined)
            else:
                active_aliases.add(alias)
                child_features[alias].add(refined)
        else:
            if feature in declarations and feature not in implicit_suppressed:
                active_aliases.add(feature)
            work.extend(feature_map.get(feature, []))
    actual = {value.split()[0] for value in locked.get(package, {}).get("dependencies", [])}
    for alias in active_aliases:
        for target, dependency, spec in declarations.get(alias, []):
            if dependency not in actual:
                witnesses.add((package, alias, dependency, str(path)))
            if target and target.is_file():
                features = set(spec.get("features", [])) | child_features[alias] | conditional[alias]
                if spec.get("default-features", True):
                    features.add("default")
                queue.append((target, features))

print(json.dumps({"packages": len(seen_features), "missing": sorted(witnesses)}, ensure_ascii=False))
