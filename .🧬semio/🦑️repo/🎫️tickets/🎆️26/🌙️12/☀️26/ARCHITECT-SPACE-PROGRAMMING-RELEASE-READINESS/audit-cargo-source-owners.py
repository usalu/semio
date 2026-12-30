"""🔎️ Audit Rust sources reachable from local runtime Cargo owners."""
import argparse
import re
import tomllib
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("manifests", nargs="+", type=Path)
parser.add_argument("--workspace-paths", action="store_true", help="Inspect member and dependency manifests without walking Rust sources.")
args = parser.parse_args()
workspace = Path.cwd()
documents = {}
manifests = set()
modules = set()
findings = []
declaration = re.compile(r'(?m)^([ \t]*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;[ \t]*(?://[^\n]*)?$')
attribute = re.compile(r'#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]')

def display(path):
    return str(path.relative_to(workspace)) if path.is_relative_to(workspace) else str(path)

def load(path):
    if path not in documents:
        documents[path] = tomllib.loads(path.read_text(encoding="utf-8"))
    return documents[path]

def report(kind, owner, detail):
    findings.append((kind, display(owner), str(detail)))

def cargo_workspace(manifest, package):
    if value := package.get("workspace"):
        return (manifest.parent / value / "Cargo.toml").resolve()
    for parent in manifest.parents:
        candidate = parent / "Cargo.toml"
        if candidate.is_file() and "workspace" in load(candidate):
            return candidate
    return manifest

def module(owner, named_root=False):
    key = (owner, named_root)
    if key in modules:
        return
    modules.add(key)
    if not owner.is_file():
        report("source", owner, "missing")
        return
    source = owner.read_text(encoding="utf-8")
    base = owner.parent if named_root or owner.name == "mod.rs" else owner.parent / owner.stem
    for declaration_match in declaration.finditer(source):
        indent, name = declaration_match.groups()
        if indent:
            continue
        attributes = []
        preceding = source[max(0, declaration_match.start() - 1500):declaration_match.start()].splitlines()
        for line in reversed(preceding):
            stripped = line.strip()
            if stripped.startswith(("#[", "# [")):
                attributes.append(stripped)
            elif stripped:
                break
        details = "\n".join(attributes)
        if re.search(r'#\s*\[\s*cfg\s*\(\s*test\s*\)', details):
            continue
        path = attribute.search(details)
        if path:
            choices = [(owner.parent / path.group(1)).resolve()]
        else:
            choices = [base / (name + ".rs"), base / name / "mod.rs"]
        resolved = next((p for p in choices if p.is_file()), None)
        if resolved:
            module(resolved, bool(path))
        else:
            location = source.count("\n", 0, declaration_match.start()) + 1
            report("module", owner, f"{location} {name} -> {' or '.join(map(display, choices))}")

def dependency_groups(document):
    yield document.get("dependencies", {})
    yield document.get("build-dependencies", {})
    if args.workspace_paths:
        yield document.get("dev-dependencies", {})
    for target in document.get("target", {}).values():
        yield target.get("dependencies", {})
        yield target.get("build-dependencies", {})
        if args.workspace_paths:
            yield target.get("dev-dependencies", {})

def manifest(path):
    path = path.resolve()
    if path in manifests:
        return
    manifests.add(path)
    if not path.is_file():
        report("manifest", path, "missing")
        return
    document = load(path)
    if args.workspace_paths:
        for member in document.get("workspace", {}).get("members", []):
            if any(char in member for char in "*?["):
                for matched in path.parent.glob(member):
                    if matched.is_dir():
                        manifest(matched / "Cargo.toml")
            else:
                manifest(path.parent / member / "Cargo.toml")
    package = document.get("package", {})
    root = cargo_workspace(path, package)
    shared = load(root).get("workspace", {}).get("dependencies", {})
    for group in dependency_groups(document):
        for key, spec in group.items():
            if not isinstance(spec, dict):
                continue
            origin = path
            if spec.get("workspace"):
                origin = root
                spec = shared.get(key)
            if isinstance(spec, dict) and spec.get("path"):
                manifest(origin.parent / spec["path"] / "Cargo.toml")
    if args.workspace_paths:
        return
    default_lib = path.parent / "src/lib.rs"
    if "lib" in document or default_lib.is_file():
        module((path.parent / document.get("lib", {}).get("path", "src/lib.rs")).resolve(), True)
    default_bin = path.parent / "src/main.rs"
    for binary in document.get("bin", [{"path": "src/main.rs"}] if default_bin.is_file() else []):
        if binary.get("path"):
            module((path.parent / binary["path"]).resolve(), True)
    build = package.get("build", "build.rs")
    if isinstance(build, str) and (build != "build.rs" or (path.parent / build).is_file()):
        module((path.parent / build).resolve(), True)

for entry in args.manifests:
    manifest(entry)
for kind, owner, detail in sorted(findings):
    print(kind, owner, detail)
print(f"Audited {len(manifests)} manifests and {len(modules)} module entries; {len(findings)} path candidates.")
