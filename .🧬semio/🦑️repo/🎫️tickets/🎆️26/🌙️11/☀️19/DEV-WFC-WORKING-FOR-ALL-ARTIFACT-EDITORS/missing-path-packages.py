"""🕳️ Lists package folders that a manifest names by path but that are absent here, reachable from a root manifest. Usage: python3 missing-path-packages.py <Cargo.toml>"""
import os, re, sys

queue, seen, missing = [os.path.normpath(sys.argv[1])], set(), {}
while queue:
    manifest = queue.pop()
    if manifest in seen: continue
    seen.add(manifest)
    base = os.path.dirname(manifest)
    text = open(manifest, encoding="utf-8").read()
    for path in re.findall(r'\bpath\s*=\s*"([^"]+)"', text):
        target = os.path.normpath(os.path.join(base, path))
        if target.endswith(".rs"):
            if not os.path.exists(target): missing.setdefault(target, manifest)
        elif os.path.exists(os.path.join(target, "Cargo.toml")): queue.append(os.path.join(target, "Cargo.toml"))
        else: missing.setdefault(target, manifest)
for target in sorted(missing): print(target)
print(len(seen), "manifests,", len(missing), "absent", file=sys.stderr)
sys.exit(bool(missing))
