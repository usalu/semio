"""🔎 Lists crates whose library source uses a workspace crate that their Cargo.toml does not declare."""
import os, re, subprocess, sys
try: import tomllib
except ModuleNotFoundError: from pip._vendor import tomli as tomllib
root = sys.argv[1]
paths = subprocess.run(["git", "-C", root, "-c", "core.quotepath=false", "ls-files", "-co", "--exclude-standard", "*Cargo.toml"], capture_output=True, text=True).stdout.splitlines()
crates = {}
for rel in paths:
    path = os.path.join(root, rel)
    if "🎫️tickets" in rel or not os.path.exists(path): continue
    try: data = tomllib.loads(open(path, encoding="utf8").read())
    except Exception as error: print("UNREADABLE", rel, error); continue
    if "package" in data: crates[data["package"]["name"].replace("-", "_")] = (path, data)
def edges(data):
    names = {data["package"]["name"].replace("-", "_")}
    for table in [data, *data.get("target", {}).values()]:
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            names |= {name.replace("-", "_") for name in table.get(kind, {})}
    return names
def modules(entry):
    seen, queue = set(), [entry]
    while queue:
        path = os.path.normpath(queue.pop())
        if path in seen or not os.path.isfile(path): continue
        seen.add(path); text = open(path, encoding="utf8", errors="replace").read(); base = os.path.dirname(path)
        for match in re.finditer(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', text):
            queue += [os.path.join(base, match[1])] if match[1] else [os.path.join(base, match[2] + ".rs"), os.path.join(base, match[2], "mod.rs")]
        queue += [os.path.join(base, match[1]) for match in re.finditer(r'include!\(\s*"([^"]+)"', text)]
    return seen
for name, (path, data) in sorted(crates.items()):
    entry = os.path.join(os.path.dirname(path), data.get("lib", {}).get("path", "src/lib.rs"))
    if not os.path.isfile(entry): continue
    missing = {}
    for file in modules(entry):
        text = re.sub(r"//[^\n]*", "", open(file, encoding="utf8", errors="replace").read())
        for used in set(re.findall(r"(?<![\w:])(?:::)?(semio_\w+)\s*::", text)) | set(re.findall(r"\buse\s+(semio_\w+)\s+as\b", text)):
            if used in crates and used not in edges(data): missing.setdefault(used, file)
    for used, file in sorted(missing.items()): print(f"{name}\n  needs {used}\n  manifest {os.path.relpath(path, root)}\n  source {os.path.relpath(file, root)}\n  provider {os.path.relpath(crates[used][0], root)}")
