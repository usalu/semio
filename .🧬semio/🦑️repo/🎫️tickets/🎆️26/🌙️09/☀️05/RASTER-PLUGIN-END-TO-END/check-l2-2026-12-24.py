#!/usr/bin/env python3
"""🔎️ Reads a frozen landing tree: conflict markers, module and manifest targets, workspace dependencies, the drawing
export's DWG lines. Findings that live already has are listed apart. `python3 check-l2-2026-12-24.py <tree> [live]`."""
import os, re, sys, tomllib, collections

SKIP = {".cache", "node_modules", "target", ".git", "dist", "__pycache__", "🗑️generated", ".venv", ".🧬semio"}
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|r(#+)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|#\s*\[\s*path\s*=\s*"([^"]*)"\s*\]|\b(include|include_str|include_bytes)!\s*\(\s*"([^"]*)"|\bmod\s+([A-Za-z_]\w*)\s*([;{])|[{}]', re.S)


def unescape(text):
    return re.sub(r"\\u\{([0-9a-fA-F]+)\}", lambda m: chr(int(m.group(1), 16)), text)


def files(root):
    for base, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP and not d.startswith("bazel-") and not os.path.islink(os.path.join(base, d))]
        for name in names:
            yield base, name, os.path.relpath(os.path.join(base, name), root)


def missing_targets(base, name, rel, source):
    stack, depth, pending = [], 0, None
    for m in TOKEN.finditer(source):
        token, inline = m.group(0), "/".join(n for n, _ in stack)
        if token == "{":
            depth += 1
        elif token == "}":
            depth -= 1
            if stack and stack[-1][1] > depth:
                stack.pop()
        elif m.group(2) is not None:
            pending = unescape(m.group(2))
        elif m.group(3):
            if not os.path.exists(os.path.normpath(os.path.join(base, unescape(m.group(4))))):
                yield f"{rel}: {m.group(3)}!({m.group(4)})"
        elif m.group(5):
            if m.group(6) == "{":
                depth += 1
                stack.append((pending or m.group(5), depth))
            else:
                folders = (os.path.join(base, inline), os.path.join(base, os.path.splitext(name)[0], inline))
                wanted = [pending] if pending else [m.group(5) + ".rs", m.group(5) + "/mod.rs"]
                if not any(os.path.exists(os.path.normpath(os.path.join(f, w))) for f in folders for w in wanted):
                    yield f"{rel}: mod {m.group(5)} {pending or ''}"
            pending = None


def read_tree(root):
    markers, targets, manifests = [], set(), {}
    for base, name, rel in files(root):
        if not name.endswith((".rs", ".ts", ".tsx", ".toml", ".json", ".py", ".md", ".lock")):
            continue
        try:
            source = open(os.path.join(base, name), encoding="utf-8").read()
        except (OSError, UnicodeDecodeError):
            continue
        if re.search(r"(?m)^(<{7} |>{7} )", source):
            markers.append(rel)
        if name.endswith(".rs"):
            targets.update(missing_targets(base, name, rel, source))
        elif name == "Cargo.toml":
            try:
                manifests[rel] = tomllib.loads(source)
            except tomllib.TOMLDecodeError as error:
                targets.add(f"{rel}: unparsable {error}")
    return markers, targets, manifests


def tables(manifest):
    for key in ("dependencies", "dev-dependencies", "build-dependencies"):
        yield manifest.get(key, {})
    for target in manifest.get("target", {}).values():
        for key in ("dependencies", "dev-dependencies", "build-dependencies"):
            yield target.get(key, {})


def dependency_findings(root, manifests):
    found = set()
    for rel, manifest in manifests.items():
        folder = os.path.dirname(rel)
        owner = manifest.get("package", {}).get("workspace")
        if owner:
            top = os.path.normpath(os.path.join(folder, owner, "Cargo.toml"))
        else:
            probe = folder
            while probe and "workspace" not in manifests.get(os.path.join(probe, "Cargo.toml"), {}):
                probe = os.path.dirname(probe)
            top = os.path.join(probe, "Cargo.toml") if probe else "Cargo.toml"
        shared = manifests.get(top, {}).get("workspace", {}).get("dependencies", {})
        for table in tables(manifest):
            for name, spec in table.items():
                if not isinstance(spec, dict):
                    continue
                if spec.get("workspace") and name not in shared:
                    found.add(f"{rel}: {name} is not in {top}")
                if "path" in spec and not os.path.exists(os.path.join(root, folder, spec["path"], "Cargo.toml")):
                    found.add(f"{rel}: {name} path {spec['path']} has no manifest")
        for name, spec in manifest.get("workspace", {}).get("dependencies", {}).items():
            if isinstance(spec, dict) and "path" in spec and not os.path.exists(os.path.join(root, folder, spec["path"], "Cargo.toml")):
                found.add(f"{rel}: workspace {name} path {spec['path']} has no manifest")
    return found


def drawing_export(root):
    for rel, manifest in manifests_cache[root].items():
        if manifest.get("package", {}).get("name", "").endswith("semio-drawing-export"):
            names = {n for table in tables(manifest) for n in table}
            return rel, sorted(n for n in names if "dwg" in n)
    return None, []


manifests_cache = {}


def inspect(root):
    markers, targets, manifests = read_tree(root)
    manifests_cache[root] = manifests
    return {"conflict markers": set(markers), "targets": targets, "dependencies": dependency_findings(root, manifests)}


if __name__ == "__main__":
    tree = sys.argv[1]
    live = sys.argv[2] if len(sys.argv) > 2 else "/Users/ueli/Documents/semio"
    mine, theirs = inspect(tree), inspect(live)
    fresh = 0
    for kind, found in mine.items():
        new = sorted(found - theirs[kind])
        fresh += len(new)
        print(f"## {kind}: {len(new)} not on live, {len(found) - len(new)} also on live")
        for line in new[:60]:
            print("  ", line)
    print("## drawing export:", *drawing_export(tree))
    sys.exit(1 if fresh else 0)
