"""🔗️ For every crate whose library sources the composed tree changes: `semio_*` paths it uses without declaring the crate,
and library sizes over the repository's per-crate limits (262144 bytes, 4000 lines, 32 files). Only what live does not have."""
import json, os, pathlib, re, subprocess, sys
import land

L = land.REPO
C = pathlib.Path.home() / "raster-integrated"
CHANGED = set(json.loads((C / "manifest.json").read_text(encoding="utf-8"))["files"])
MANIFESTS = [p for p in subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "-z", "--", "*Cargo.toml"], cwd=L, capture_output=True).stdout.decode().split("\0") if p and not p.startswith(".")]
MANIFESTS = sorted(set(MANIFESTS) | {p for p in CHANGED if p.endswith("Cargo.toml")})


def read(path, composed):
    file = C / "new" / path if composed and path in CHANGED else L / path
    try:
        return file.read_text(errors="replace")
    except OSError:
        return None


def sources(entry, composed, cache):
    seen = {}

    def walk(path, root=False):
        path = os.path.normpath(path)
        if path in seen:
            return
        key = (path, composed and path in CHANGED)
        if key not in cache:
            cache[key] = read(path, composed)
        text = cache[key]
        if text is None:
            return
        seen[path] = text
        folder = os.path.dirname(path)
        base = folder if root or os.path.basename(path) in ("🦀️.rs", "lib.rs", "mod.rs") else path[:-3]
        attributes = ""
        for raw in text.split("\n"):
            line = raw.strip()
            if line.startswith("//"):
                continue
            if line.startswith("#["):
                attributes += line
            found = re.search(r"(?:^|\]|\s)mod\s+(\w+)\s*;", line)
            if found:
                if not re.search(r"cfg\((all\()?test", attributes):
                    named = re.search(r'path\s*=\s*"([^"]+)"', attributes)
                    for option in ([folder + "/" + named.group(1)] if named else [base + "/" + found.group(1) + ".rs", base + "/" + found.group(1) + "/mod.rs"]):
                        walk(option)
                attributes = ""
            elif line and not line.startswith("#["):
                attributes = ""
            included = re.search(r'include!\(\s*"([^"]+)"', line)
            if included:
                walk(folder + "/" + included.group(1))

    walk(entry, True)
    return seen


def measure(manifest, composed, cache):
    text = read(manifest, composed)
    if text is None or "[package]" not in text:
        return None
    lib = re.search(r'(?ms)^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', text)
    files = sources(os.path.join(os.path.dirname(manifest), lib.group(1) if lib else "src/lib.rs"), composed, cache)
    if not files:
        return None
    declared = {name.replace("-", "_") for name in re.findall(r"(?m)^\s*([\w-]+)\s*(?:\.workspace\s*)?=", text)}
    declared |= {name.replace("-", "_") for name in re.findall(r"dependencies\.([\w-]+)\]", text)}
    name = re.search(r'(?ms)^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text).group(1).replace("-", "_")
    renamed = re.search(r'(?ms)^\[lib\][^\[]*?^name\s*=\s*"([^"]+)"', text)
    own = {name, renamed.group(1) if renamed else name}
    used = {}
    for path, body in files.items():
        code = re.sub(r"(?m)^\s*//.*$", "", body)
        code = re.split(r"(?m)^\s*#\[cfg\(test\)\]\s*\n\s*mod \w+\s*\{", code)[0]
        for crate in re.findall(r"(?<![\w:])(?:::)?(semio_\w+)::", code):
            if crate not in declared and crate not in own and not re.search(rf"\b(?:mod|as) {crate}\b", code):
                used.setdefault(crate, path)
    over = []
    size, lines = sum(len(body.encode()) for body in files.values()), sum(body.count("\n") for body in files.values())
    if size > 262144:
        over.append(f"{size} bytes")
    if lines > 4000:
        over.append(f"{lines} lines")
    if len(files) > 32:
        over.append(f"{len(files)} files")
    return set(files), used, over


def main():
    cache, checked, missing, limits = {}, 0, [], []
    for manifest in MANIFESTS:
        now = measure(manifest, True, cache)
        if not now or not (now[0] & CHANGED or manifest in CHANGED):
            continue
        checked += 1
        before = measure(manifest, False, cache) or (set(), {}, [])
        for crate, path in now[1].items():
            if crate not in before[1]:
                missing.append((manifest, crate, path))
        grown = [entry for entry in now[2] if entry.split()[1] not in {other.split()[1] for other in before[2]}]
        if grown:
            limits.append((manifest, grown))
    print(f"{checked} crates with changed sources")
    print(f"== UNDECLARED: {len(missing)}")
    for manifest, crate, path in missing:
        print(crate, "::", manifest.split("📦️packages")[0][-80:], "used in", path[-80:])
    print(f"== NEWLY OVER LIMITS: {len(limits)}")
    for manifest, over in limits:
        print(manifest.split("📦️packages")[0][-90:], over)


if __name__ == "__main__":
    main()
