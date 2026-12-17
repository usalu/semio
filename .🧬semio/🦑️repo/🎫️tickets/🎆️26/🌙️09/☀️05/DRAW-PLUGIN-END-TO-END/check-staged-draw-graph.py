import difflib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from functools import cache

capture_path, lane, output, root_name, *patches = sys.argv[1:]
lane, output = Path(lane).resolve(), Path(output).resolve()
output.mkdir(parents=True, exist_ok=True)
units = {u["id"]: u for u in json.loads(Path(capture_path).read_text())["graph"]["units"]}
modules = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*((?:pub(?:\([^)]*\))?\s+)?mod\s+\w+);')
includes = re.compile(r'(?P<macro>include|include_str|include_bytes)!\("(?P<name>[^"]+)"\)(?P<semi>;?)')
staged = {}
live_crates = set(os.environ.get("DRAW_GRAPH_LIVE_CRATES", "").split(","))
link_crates = set(os.environ.get("DRAW_GRAPH_LINK_CRATES", "").split(","))
external_overrides = json.loads(os.environ.get("DRAW_GRAPH_EXTERNALS", "{}"))

def changed_files(patch):
    if patch.startswith("*** Begin Patch"):
        for record in re.split(r"(?m)(?=^\*\*\* Update File: )", patch)[1:]:
            path_and_diff = record.splitlines(keepends=True)
            path = Path(path_and_diff[0].removeprefix("*** Update File: ").strip()).resolve()
            original = path.read_text()
            current = staged.get(path, original)
            for change in re.split(r"(?m)^@@[^\n]*\n", "".join(path_and_diff[1:]))[1:]:
                rows = [line for line in change.splitlines(keepends=True) if line.startswith((" ", "-", "+"))]
                old = "".join(line[1:] for line in rows if line[0] != "+")
                new = "".join(line[1:] for line in rows if line[0] != "-")
                if current.count(old) != 1:
                    raise ValueError(f"{path}: ambiguous update {old[:120]}")
                current = current.replace(old, new, 1)
            staged[path] = current
        return
    for record in re.split(r"(?m)(?=^--- a/)", patch):
        if not record.strip():
            continue
        rows = record.splitlines(keepends=True)
        path = Path(rows[0].removeprefix("--- a/").strip()).resolve()
        source = path.read_text().splitlines(keepends=True) if path.exists() else []
        original = "".join(source)
        current = staged.get(path, original)
        delta = 0
        for line in rows[2:] + ["@@ sentinel\n"]:
            if line.startswith("@@"):
                if delta:
                    old = "".join(old_rows)
                    new = "".join(new_rows)
                    if old:
                        occurrences = [m.start() for m in re.finditer(re.escape(old), current)]
                        if not occurrences:
                            if current.count(new) == 1 and new:
                                continue
                            raise ValueError(f"{path}: missing update {old[:120]}")
                        expected = sum(map(len, source[:expected_line]))
                        found = min(occurrences, key=lambda offset: abs(expected - offset))
                        current = current[:found] + new + current[found + len(old):]
                    elif not current:
                        current = new
                    else:
                        raise ValueError(f"{path}: unsupported pure insertion into non-empty file")
                match = re.match(r"@@ -(\d+)", line)
                expected_line = max(0, int(match[1]) - 1) if match else 0
                delta += 1
                old_rows, new_rows = [], []
            elif line.startswith((" ", "-", "+")):
                if line[0] != "+":
                    old_rows.append(line[1:])
                if line[0] != "-":
                    new_rows.append(line[1:])
        staged[path] = current

for patch in patches:
    changed_files(Path(patch).read_text())

@cache
def source(path):
    if path in staged:
        return staged[path]
    return path.read_text()

@cache
def edited_path(path):
    if path in staged:
        return True
    content = source(path)
    candidates = [m[1] for m in modules.finditer(content)] + [m["name"] for m in includes.finditer(content) if m["macro"] == "include"]
    for filename in candidates:
        target = (path.parent / filename).resolve()
        if target.is_file() and target.suffix == ".rs" and edited_path(target):
            return True
    return False

def rewritten(path):
    content = source(path)
    def replace_include(m):
        target = (path.parent / m["name"]).resolve()
        if m["macro"] == "include" and (target in staged or target.is_file() and edited_path(target)):
            return rewritten(target)
        if m["macro"] == "include_str" and target in staged:
            return json.dumps(staged[target], ensure_ascii=False) + m["semi"]
        return m["macro"] + "!(" + json.dumps(str(target), ensure_ascii=False) + ")" + m["semi"]
    def replace_module(m):
        target = (path.parent / m[1]).resolve()
        if target in staged or target.is_file() and edited_path(target):
            value = rewritten(target)
            inner = list(re.finditer(r"(?m)^#!\[[^\n]+\]\n", value))
            header = "".join(x[0].replace("#![", "#[", 1) for x in inner)
            for line in reversed(inner):
                value = value[:line.start()] + value[line.end():]
            return f"{header}{m[2]} {{\n{value}\n}}"
        return f"#[path = {json.dumps(str(target), ensure_ascii=False)}]\n{m[2]};"
    return modules.sub(replace_module, includes.sub(replace_include, content))

fingerprints = tuple((lane / "debug/build").glob("*/*/fingerprint/lib-*"))
metadata = {}
markers = {}
for path in fingerprints:
    if path.suffix == ".json":
        continue
    fingerprint = path.read_text().strip()
    if not re.fullmatch(r"[a-f0-9]{16}", fingerprint):
        continue
    name = path.name.removeprefix("lib-")
    mark = int.from_bytes(bytes.fromhex(fingerprint), "little")
    native = path.parents[1] / "out"
    artifacts = [p for p in native.glob(f"lib{name}-*") if p.suffix in (".rmeta", ".dylib", ".dll", ".so")]
    if len(artifacts) == 1:
        markers[mark] = artifacts[0]
        metadata.setdefault(name, []).append((path.with_suffix(".json"), artifacts[0], mark))


by_name = {}
for unit in units.values():
    if unit["kind"] in ("library", "proc-macro"):
        by_name.setdefault(unit["name"], []).append(unit)

def unique_unit(name):
    choices = by_name[name]
    if len(choices) != 1:
        raise ValueError(f"expected exactly one {name}: {[(x['platform'], x['kind']) for x in choices]}")
    return choices[0]

extern_dirs = sorted(set(p.parent for p in markers.values()))
rustc = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()

@cache
def overlay_needed(unit_id):
    unit = units[unit_id]
    entry = Path(unit["entry"]).resolve()
    if unit["kind"] == "proc-macro" and unit["name"] not in live_crates and Path(unit["manifest"]).resolve() not in staged and not edited_path(entry):
        return False
    if unit["name"] in live_crates:
        return True
    if unit["provenance"]["kind"] == "workspace" and (Path(unit["manifest"]).resolve() in staged or edited_path(entry)):
        return True
    return any(overlay_needed(d["unit"]) for d in unit["dependencies"] if d["unit"] in units
               and units[d["unit"]]["kind"] == "library")

@cache
def build(unit_id, own_marker=None):
    unit = units[unit_id]
    name = unit["name"]
    entries = [item for item in metadata.get(name, ()) if own_marker is None or own_marker == item[2]]
    if own_marker is None and len(entries) > 1:
        matching = [item for item in entries if sorted(json.loads(json.loads(item[0].read_text())["features"])) == sorted(unit["features"])]
        if len(matching) == 1:
            entries = matching
    missing = not entries and own_marker is None and os.environ.get("DRAW_GRAPH_ALLOW_MISSING") == "1" and overlay_needed(unit_id)
    if len(entries) != 1 and not missing:
        raise ValueError(f"{name}: ambiguous original artifact {own_marker}: {entries}")
    if entries:
        fp, native, _ = entries[0]
        if not overlay_needed(unit_id):
            return native
        baseline = {dep: mark for _, dep, _, mark in json.loads(fp.read_text())["deps"]}
    else:
        baseline = {}
    dependencies = {d["externName"]: units[d["unit"]] for d in unit["dependencies"] if d["unit"] in units}
    if missing:
        for alias, dependency in dependencies.items():
            matching = [item for item in metadata.get(alias, ()) if sorted(json.loads(json.loads(item[0].read_text())["features"])) == sorted(dependency["features"])]
            if len(matching) == 1:
                baseline[alias] = matching[0][2]
    manifest = Path(unit["manifest"]).resolve()
    if manifest in staged or os.environ.get("DRAW_GRAPH_CURRENT_MANIFEST") == "1":
        before = set(re.findall(r"(?m)^([a-z0-9_-]+)\s*=\s*\{[^\n]*path\s*=", manifest.read_text()))
        after = set(re.findall(r"(?m)^([a-z0-9_-]+)\s*=\s*\{[^\n]*path\s*=", staged.get(manifest, manifest.read_text())))
        additions = after - before
        if os.environ.get("DRAW_GRAPH_CURRENT_MANIFEST") == "1":
            text = staged.get(manifest, manifest.read_text())
            section = re.search(r"(?ms)^\[dependencies\]\s*\n(.*?)(?=^\[|\Z)", text)
            current = set(re.findall(r"(?m)^([a-z0-9_-]+)\s*=\s*\{[^\n]*path\s*=", section.group(1))) if section else set()
            additions |= {name for name in current if name.replace("-", "_") in by_name and name.replace("-", "_") not in dependencies}
        for dependency in sorted(additions):
            dependency = dependency.replace("-", "_")
            if dependency in external_overrides:
                continue
            seen, candidates, pending = set(), set(), [unit]
            while pending:
                current = pending.pop()
                if current["id"] in seen:
                    continue
                seen.add(current["id"])
                if current["name"] == dependency:
                    candidates.add(current["id"])
                pending.extend(units[d["unit"]] for d in current["dependencies"] if d["unit"] in units and units[d["unit"]]["kind"] == "library")
            dependencies[dependency] = units[next(iter(candidates))] if len(candidates) == 1 else unique_unit(dependency)
    externs = []
    for alias, artifact in external_overrides.items():
        externs.extend(("--extern", f"{alias}={artifact}"))
    for alias, dep in dependencies.items():
        mark = baseline.get(alias)
        if mark is None:
            frontier, seen = list(baseline.items()), set()
            while frontier and mark is None:
                next_frontier, found = [], set()
                for owner_name, current_mark in frontier:
                    if (owner_name, current_mark) in seen:
                        continue
                    seen.add((owner_name, current_mark))
                    matches = [item for item in metadata.get(owner_name, ()) if item[2] == current_mark]
                    if len(matches) != 1:
                        continue
                    for _, dep_name, _, dep_mark in json.loads(matches[0][0].read_text())["deps"]:
                        if dep_name == alias:
                            found.add(dep_mark)
                        else:
                            next_frontier.append((dep_name, dep_mark))
                if len(found) > 1:
                    raise ValueError(f"{name}: ambiguous inherited dependency {alias}")
                if found:
                    mark = next(iter(found))
                frontier = next_frontier
        if mark is not None and mark in markers:
            artifact = build(dep["id"], mark) if overlay_needed(dep["id"]) else markers[mark]
        elif overlay_needed(dep["id"]):
            artifact = build(dep["id"])
        elif len(metadata.get(alias, ())) == 1:
            artifact = metadata[alias][0][1]
        elif missing:
            matches = [item for item in metadata.get(alias, ()) if sorted(json.loads(json.loads(item[0].read_text())["features"])) == sorted(dep["features"])]
            if len(matches) != 1:
                raise ValueError(f"{name}: ambiguous feature-matched dependency {alias}")
            artifact = matches[0][1]
        else:
            raise ValueError(f"{name}: missing or ambiguous baseline dependency {alias}")
        externs.extend(("--extern", f"{alias}={artifact}"))
        if os.environ.get("DRAW_GRAPH_LINK_ALL") == "1" and artifact.suffix == ".rmeta" and artifact.with_suffix(".rlib").exists():
            externs.extend(("--extern", f"{alias}={artifact.with_suffix('.rlib')}"))
    link_all = os.environ.get("DRAW_GRAPH_LINK_ALL") == "1"
    tag = __import__("hashlib").sha256(f"{unit_id}:{own_marker}".encode()).hexdigest()[:16] if link_all else ""
    dest = output / (f"lib{name}-{tag}.rmeta" if link_all else f"lib{name}.rmeta")
    print(f"Checking {name}", flush=True)
    env = dict(os.environ)
    env.update({k:v for k,v in unit["compilerEnvironment"].items() if v is not None and k.startswith("CARGO_")})
    entry = Path(unit["entry"]).resolve()
    use_stdin = edited_path(entry)
    requested = f"metadata={dest},link={dest.with_suffix('.rlib')}" if name in link_crates or link_all else f"metadata={dest}"
    args = [rustc, "--cap-lints=allow", "--crate-name", name, "--crate-type=lib", f"--emit={requested}", f"-Cmetadata=draw_staged{tag}",
            *unit["compilerArguments"], "-" if use_stdin else str(entry), "-L", f"dependency={output}"]
    for path in extern_dirs:
        args.extend(("-L", f"dependency={path}"))
    for feature in unit["features"]:
        args.extend(("--cfg", f'feature="{feature}"'))
    args.extend(externs)
    result = subprocess.run(args, input=rewritten(entry) if use_stdin else None, text=True, env=env)
    if result.returncode:
        raise SystemExit(result.returncode)
    return dest

root = unique_unit(root_name)
print(build(root["id"]), flush=True)
