"""📏️ Refuses a component closure in which the compiler admission request of a crate would not fit: the compiler broker reads 65,536 bytes and hangs up without an answer on more.
For every package of the component's graph it sums the artifact paths of the direct dependencies as they will lie in the build lane.
usage: python3 -I admission-size-check.py TREE [LIMIT=60000]; exit 1 names every package over the limit."""
import glob, os, sys

try:
    import tomllib
except ImportError:
    newer = sorted(glob.glob(os.path.expanduser("~/.local/share/uv/python/*/bin/python3.1[1-9]")) + glob.glob("/opt/homebrew/bin/python3.1[1-9]"))
    if not newer:
        sys.exit("[admission] needs Python 3.11 or newer")
    os.execv(newer[-1], [newer[-1], "-I", *sys.argv])

here = os.path.dirname(os.path.abspath(__file__))
tree, limit = os.path.abspath(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 60000
walk = open(here + "/hotfix-1223f-units.py", encoding="utf-8").read()
walk = walk[:walk.index("token = re.compile")]
skip = """        if path is None or (spec.get("optional") and name not in enabled):
            continue
"""
assert walk.count(skip) == 1
walk = walk.replace(skip, """        if spec.get("optional") and name not in enabled:
            continue
        externs.setdefault(folder, {})[name] = (spec.get("package", name), path)
        if path is None:
            continue
""")
graph = {"__name__": "walk", "externs": {}}
argv, sys.argv = sys.argv, ["walk", tree]
exec(walk, graph)
sys.argv = argv

lane = os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m/u/l/q000000")
digest = "0" * 16

def artifact(dependency):
    package, path = dependency
    if path is not None:
        package = graph["manifest"](path)["package"]["name"]
    return f"{lane}/wasm32-wasip2/prototype/build/{package}/{digest}/out/lib{package.replace('-', '_')}-{digest}.rmeta"

sizes = sorted(((sum(len(artifact(each).encode()) for each in needs.values()), len(needs), graph["manifest"](folder)["package"]["name"]) for folder, needs in graph["externs"].items()), reverse=True)
print(f"[admission] {len(graph['edges'])} packages; three largest:")
for size, count, name in sizes[:3]:
    print(f"[admission]   {size} bytes, {count} dependencies, {name}")
over = [row for row in sizes if row[0] > limit]
if over:
    print(f"[admission] {len(over)} package(s) over {limit} bytes: " + ", ".join(row[2] for row in over))
    sys.exit(1)
