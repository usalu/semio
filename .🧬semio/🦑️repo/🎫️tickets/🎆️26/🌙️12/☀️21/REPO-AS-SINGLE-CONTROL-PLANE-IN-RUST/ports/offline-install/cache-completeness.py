import json, pathlib, platform, re, subprocess, sys

"""🧮️ Names the registry packages of every JavaScript lock that this host would install and the repo's Bun cache does not hold. Reads only."""
root = pathlib.Path(__file__).resolve().parents[9]
cache = root / ".cache/b/d/m/bun-cache"
system = {"Darwin": "darwin", "Linux": "linux", "Windows": "win32"}[platform.system()]
cpu = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x64", "AMD64": "x64"}[platform.machine()]


def fits(rule, value):
    if rule is None:
        return True
    rules = [rule] if isinstance(rule, str) else rule
    if "!" + value in rules:
        return False
    allowed = [item for item in rules if not item.startswith("!") and item != "none"]
    return value in allowed or (not allowed and "none" not in rules)


held = set()
for entry in list(cache.iterdir()) + [child for scope in cache.glob("@*") for child in scope.iterdir()]:
    if "@@" in entry.name and entry.is_dir() and not entry.is_symlink():
        try:
            manifest = json.loads((entry / "package.json").read_text())
            held.add((manifest["name"], manifest["version"].split("+")[0]))
        except (OSError, ValueError, KeyError):
            pass
listed = subprocess.run(["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "bun.lock", "*/bun.lock"], capture_output=True, text=True, check=True).stdout.split("\0")
locks = [name for name in listed if name and "🎫️tickets" not in name]
needed, other, foreign = {}, set(), set()
for name in locks:
    text = re.sub(r'("(?:[^"\\]|\\.)*")|,(?=\s*[}\]])', lambda match: match.group(1) or "", (root / name).read_text())
    lock = json.loads(text)
    rows = lock.get("packages", {})
    sections = ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies")
    queue = [(label, dependency) for label, workspace in lock.get("workspaces", {}).items() for section in sections for dependency in workspace.get(section, {})]
    queue = [(lock["workspaces"][label].get("name", ""), dependency) for label, dependency in queue]
    seen = set()
    while queue:
        parent, dependency = queue.pop()
        parts = re.findall(r"@[^/]+/[^/]+|[^/]+", parent)
        key = next((candidate for length in range(len(parts), -1, -1) if (candidate := "/".join(parts[:length] + [dependency])) in rows), None)
        if key is None or key in seen:
            continue
        seen.add(key)
        row = rows[key]
        package, _, version = row[0].rpartition("@")
        meta = next((item for item in row[1:] if isinstance(item, dict)), {})
        if not (fits(meta.get("os"), system) and fits(meta.get("cpu"), cpu)):
            foreign.add(row[0])
            continue
        if re.fullmatch(r"\d+\.\d+\.\d+([-+].*)?", version):
            needed.setdefault((package, version.split("+")[0]), set()).add(name)
        else:
            other.add(row[0])
        queue.extend((key, child) for section in sections for child in meta.get(section, {}))
missing = sorted(key for key in needed if key not in held)
print(f"locks: {', '.join(locks)}")
print(f"cache entries read: {len(held)}; needed on {system}-{cpu}: {len(needed)}; other platforms: {len(foreign)}; not from a registry: {len(other)}; missing: {len(missing)}")
for package, version in missing:
    print(f"  {package}@{version}  ({', '.join(sorted(needed[(package, version)]))})")
if "--other" in sys.argv:
    print("\n".join(sorted(other)))
