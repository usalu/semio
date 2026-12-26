"""🧮️ Lists the direct dependencies of a crate whose names occur in none of the sources its root reaches, and the size of its broker request without them."""
import json, os, re, sys

manifest, log = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None
base = os.path.dirname(os.path.abspath(manifest))
text = open(manifest).read()
root = os.path.normpath(os.path.join(base, re.search(r'(?ms)^\[lib\].*?^path *= *"([^"]+)"', text)[1]))
seen, queue, missing = {}, [(root, True)], []
while queue:
    path, own = queue.pop()
    path = os.path.normpath(path)
    if path in seen:
        continue
    if not os.path.exists(path):
        missing.append(path)
        continue
    body = seen[path] = open(path, errors="replace").read()
    folder = os.path.dirname(path)
    for match in re.finditer(r'(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', body):
        head = body[:match.start()].rsplit(";", 1)[-1].rsplit("}", 1)[-1]
        named = re.findall(r'path\s*=\s*"([^"]+)"', head)
        options = [os.path.join(folder, n) for n in named] or [os.path.join(folder, match[1] + ".rs"), os.path.join(folder, match[1], "mod.rs")]
        queue += [(o, False) for o in options if named or os.path.exists(o)]
    for name in re.findall(r'include!\(\s*"([^"]+)"', body):
        queue.append((os.path.join(folder, name), False))
section, rows = None, []
for line in text.splitlines():
    if line.startswith("["):
        section = line.strip("[]")
    elif section == "dependencies" and (m := re.match(r"([A-Za-z0-9_-]+)(?:\.workspace)? *=", line)):
        rows.append((m[1], "optional = true" in line))
words = set(re.findall(r"\w+", "\n".join(seen.values())))
features = text[text.find("[features]"):] if "[features]" in text else ""
unused = [n for n, optional in rows if not optional and n.replace("-", "_") not in words]
print(f"{len(seen)} sources reached, {len(missing)} missing, {len(rows)} dependencies, {len(unused)} never named")
for path in missing:
    print("missing", path[-110:])
print("named in features:", [n for n in unused if n in features])
for n in unused:
    print("unused", n)
if log:
    for line in open(log, errors="replace"):
        if "rustc --crate-name semio_s_artifact_bim_model " in line and len(line) > 200000:
            paths = [v.split("=", 1)[1] for v in re.findall(r"--extern (?:priv:|noprelude:)?(\S+=\S+)", line)]
            drop = {n for n in unused}
            kept = [p for p in paths if p.split("/build/")[-1].split("/")[0] not in drop]
            size = lambda a, d: sum(len(json.dumps(p)) + 1 + d for p in a)
            print("paths", len(paths), "kept", len(kept), "bytes now", size(paths, 0), "kept", size(kept, 0), "kept in component build", size(kept, 4))
            break
