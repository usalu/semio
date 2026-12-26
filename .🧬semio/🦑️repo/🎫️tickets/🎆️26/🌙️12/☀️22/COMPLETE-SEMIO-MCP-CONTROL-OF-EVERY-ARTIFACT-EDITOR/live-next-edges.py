"""🔩️ For the locks cargo cannot resolve offline (their versions are newer than the downloaded index): adds the edges the manifests declare and
the lock entries lack, with check-locks.py and add-lock-edges.py, never changing a version. python3 live-next-edges.py [tree] [--write]"""
import json, os, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
arguments = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
tree = str(pathlib.Path(arguments[0] if arguments else "/Users/ueli/Documents/semio/.cache/native-mcp/live-next").resolve())
write, sys.argv = "--write" in sys.argv, sys.argv[:1]
source = (here / "check-locks.py").read_text()
assert "ROOT = '/Users/ueli/Documents/semio'" in source
check = {"__name__": "check"}
exec(source.replace("ROOT = '/Users/ueli/Documents/semio'", f"ROOT = {tree!r}"), check)
functions = (here / "add-lock-edges.py").read_text()
space = {"check": check, "manifests": check["manifests"], "re": re, "ROOT": tree}
exec(functions[functions.index("def version("):functions.index("locks = sorted(check['walk']")], space)
refused_all, changed = {}, []
for lock in sorted(check["walk"]("Cargo.lock")):
    path = os.path.relpath(lock, tree)
    edges, added, refused = space["plan"](lock)
    for name in refused:
        refused_all.setdefault(name, []).append(path)
    if edges or added:
        changed.append((path, sorted(f"{package[0]} -> {edge}" for package, new in edges.items() for edge in new) + sorted(f"+ {name}" for name in added)))
        if write:
            space["apply"](lock, edges, added)
for path, edges in changed:
    print(path, "|", "; ".join(edges)[:300])
print(f"{len(changed)} locks {'changed' if write else 'would change'}; refused (need a registry package the lock lacks): {({name: len(paths) for name, paths in refused_all.items()})}")
for name, paths in refused_all.items():
    print("refused", name, "in", paths[:4])
