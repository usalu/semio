import functools
from pathlib import Path
import sys
import tomllib

@functools.cache
def manifest(path):
    try:
        return tomllib.loads(path.read_text())
    except (OSError, ValueError):
        return {}

def workspace(path, document):
    owner = document.get("package", {}).get("workspace")
    candidates = [(path.parent / owner / "Cargo.toml").resolve()] if isinstance(owner, str) else [folder / "Cargo.toml" for folder in path.parents]
    for candidate in candidates:
        parsed = manifest(candidate)
        if "workspace" in parsed:
            return candidate.parent, parsed["workspace"]
    return None, {}

def dependency_tables(document):
    names = ("dependencies", "dev-dependencies", "build-dependencies")
    for section in [document, *document.get("target", {}).values()]:
        for name in names:
            yield from section.get(name, {}).items()

def local_dependency(parent, doc, setting, name):
    if not isinstance(setting, dict):
        return None
    if isinstance(setting.get("path"), str):
        return (parent.parent / setting["path"] / "Cargo.toml").resolve()
    if setting.get("workspace") is True:
        root, config = workspace(parent, doc)
        base = config.get("dependencies", {}).get(name)
        if isinstance(base, dict) and isinstance(base.get("path"), str):
            return (root / base["path"] / "Cargo.toml").resolve()
    return None

def available(document, feature):
    if feature in document.get("features", {}) or feature == "default":
        return True
    explicit = {item[4:] for effects in document.get("features", {}).values() for item in effects if item.startswith("dep:")}
    return feature not in explicit and any(name == feature and isinstance(spec, dict) and spec.get("optional") is True for name, spec in dependency_tables(document))

def main():
    start = Path(sys.argv[1]).resolve()
    data = manifest(start)
    pending = [member / "Cargo.toml" for pattern in data["workspace"]["members"] for member in start.parent.glob(pattern) if member.is_dir()]
    checked = set()
    issues = set()
    root = start.parent.parent
    while pending:
        path = pending.pop().resolve()
        doc = manifest(path)
        if path in checked or not doc:
            continue
        checked.add(path)
        dependencies = {}
        for name, spec in dependency_tables(doc):
            dependency = local_dependency(path, doc, spec, name)
            if dependency is None:
                continue
            dependencies.setdefault(name, set()).add(dependency)
            pending.append(dependency)
            child = manifest(dependency)
            for feature in spec.get("features", []):
                if child and not available(child, feature):
                    issues.add((path, dependency, name, feature))
        for effects in doc.get("features", {}).values():
            for effect in effects:
                if "/" not in effect:
                    continue
                dependency_name, feature = effect.split("/", 1)
                name = dependency_name.removesuffix("?")
                for dependency in dependencies.get(name, ()):
                    child = manifest(dependency)
                    if child and not available(child, feature):
                        issues.add((path, dependency, name, feature))
    print(f"{len(checked)} local package manifests, {len(issues)} unresolved local feature edges")
    for path, target, name, feature in sorted(issues):
        print(f"{path.relative_to(root)} -> {name}/{feature} -> {target.relative_to(root)}")

if __name__ == "__main__":
    main()
