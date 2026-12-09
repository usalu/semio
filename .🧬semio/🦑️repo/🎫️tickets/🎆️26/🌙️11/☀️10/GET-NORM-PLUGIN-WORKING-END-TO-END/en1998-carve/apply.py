import pathlib, re, json, subprocess
G = pathlib.Path(__file__).resolve().parent.parent / "🗑️generated" / "en1998-carve"
import sys
T = pathlib.Path(sys.argv[1]) / "tree" if len(sys.argv) > 1 else G / "stage" / "tree"
E = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998"
SUB = E + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
M = SUB + "/🧬️schema/📸️snapshot"
V = "️"
DIRS = {"site": "🌍"+V+"site", "loads": "📊"+V+"loads", "geotechnical": "⛰"+V+"geotechnical", "buildings": "🏢"+V+"buildings", "bridges": "🌉"+V+"bridges", "assets": "🏭"+V+"assets"}
DEPS = {"site": [], "loads": [], "geotechnical": [], "buildings": ["loads"], "bridges": ["loads"], "assets": ["loads"]}
DESC = {"site": "site and ground", "loads": "variable actions", "geotechnical": "geotechnical rows", "buildings": "building rows", "bridges": "bridge rows", "assets": "asset rows"}
NAME = lambda d: "semio-s-artifact-norm-en1998-model-" + d
WS = "/".join([".."] * 9)
FW = "../" * 14 + "🧰️framework/🔨️modules/"
def cargo(d):
    deps = [
        f'semio-framework-dsl-record = {{ path = "{FW}🗣️dsl/🧬️schema/📦️packages/🦀️rust" }}',
        "semio-framework-dsl-record-derive = { workspace = true }",
        f'semio-framework-pack-json = {{ path = "{FW}🎒️pack/🔤️json/📦️packages/🦀️rust" }}',
        "semio-framework-value = { workspace = true }",
        "semio-framework-value-derive = { workspace = true }",
        "serde = { workspace = true, optional = true }",
    ] + [f"{NAME(x)} = {{ workspace = true }}" for x in DEPS[d]]
    feats = ", ".join(['"dep:serde"'] + [f'"{NAME(x)}/test-support"' for x in DEPS[d]])
    dev = ["serde = { workspace = true }"] + [f'{NAME(x)} = {{ workspace = true, features = ["test-support"] }}' for x in DEPS[d]]
    return f'''[package]
workspace = "{WS}"
name = "{NAME(d)}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "EN 1998 model: {DESC[d]}"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + "\n".join(deps) + f'''

[features]
test-support = [{feats}]

[dev-dependencies]
''' + "\n".join(dev) + "\n"
def w(path, text):
    p = T / path
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text, encoding="utf-8")
def r(path): return (pathlib.Path("/Users/ueli/Documents/semio") / path).read_text(encoding="utf-8")
longest = 0
for d, name in DIRS.items():
    for src in sorted((G / "out" / d).rglob("🦀️.rs")):
        w(f"{M}/{name}/{src.relative_to(G / 'out' / d)}", src.read_text(encoding="utf-8"))
    w(f"{M}/{name}/📦️packages/🦀️rust/Cargo.toml", cargo(d))
    longest = max(longest, len(f"{M}/{name}/📦️packages/🦀️rust/Cargo.toml".encode()))
print("longest path bytes", longest)
w(f"{M}/🦀️.rs", (G / "out" / "model.rs").read_text(encoding="utf-8"))
order = sorted(DIRS)
mc = r(f"{M}/📦️packages/🦀️rust/Cargo.toml")
mc = mc.replace("semio-s-artifact-norm-en1998-model-typescript = { workspace = true }\n", "semio-s-artifact-norm-en1998-model-typescript = { workspace = true }\n" + "".join(f"{NAME(d)} = {{ workspace = true }}\n" for d in order), 1)
mc = mc.replace('test-support = ["dep:serde", "semio-s-plugin-norm-compliance/test-support"]', 'test-support = ["dep:serde", "semio-s-plugin-norm-compliance/test-support"' + "".join(f', "{NAME(d)}/test-support"' for d in order) + "]", 1)
mc = mc.rstrip("\n") + "\n" + "".join(f'{NAME(d)} = {{ workspace = true, features = ["test-support"] }}\n' for d in order)
w(f"{M}/📦️packages/🦀️rust/Cargo.toml", mc)
ws = r(E + "/Cargo.toml")
anchor = '    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️typescript-twin/📦️packages/🦀️rust",\n'
assert anchor in ws
ws = ws.replace(anchor, anchor + "".join(f'    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/{DIRS[d]}/📦️packages/🦀️rust",\n' for d in order), 1)
anchor2 = '[workspace.dependencies.semio-s-artifact-norm-en1998-model-proto]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️proto-twin/📦️packages/🦀️rust"\n\n'
assert anchor2 in ws
ws = ws.replace(anchor2, anchor2 + "".join(f'[workspace.dependencies.{NAME(d)}]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/{DIRS[d]}/📦️packages/🦀️rust"\n\n' for d in order), 1)
w(E + "/Cargo.toml", ws)
bo = r("📋️build-owners.json")
anchor3 = '    {\n      "name": "semio-s-artifact-norm-en1998-model-graphql",'
assert bo.count(anchor3) == 1
def entry(d):
    root = f"{M}/{DIRS[d]}/📦️packages/🦀️rust"
    return f'    {{\n      "name": "{NAME(d)}",\n      "root": "{root}",\n      "manifest": "{root}/Cargo.toml",\n      "packages": []\n    }},\n'
bo = bo.replace(anchor3, "".join(entry(d) for d in order if d < "graphql") + anchor3, 1)
anchor4 = '    {\n      "name": "semio-s-artifact-norm-en1998-model-proto",'
bo = bo.replace(anchor4, "".join(entry(d) for d in order if "graphql" < d < "proto") + anchor4, 1)
anchor5 = '    {\n      "name": "semio-s-artifact-norm-en1998-model-typescript",'
bo = bo.replace(anchor5, "".join(entry(d) for d in order if "proto" < d < "typescript") + anchor5, 1)
json.loads(bo)
w("📋️build-owners.json", bo)
def lock(path, serde):
    t = r(path)
    m = re.search(r'\[\[package\]\]\nname = "semio-s-artifact-norm-en1998-model"\nversion = "0.1.0"\ndependencies = \[\n(.*?)\]\n', t, re.S)
    deps = [x.strip().strip('",') for x in m.group(1).splitlines()]
    deps = sorted(set(deps) | {NAME(d) for d in order})
    new = 'name = "semio-s-artifact-norm-en1998-model"\nversion = "0.1.0"\ndependencies = [\n' + "".join(f' "{x}",\n' for x in deps) + "]\n"
    t = t[:m.start()] + "[[package]]\n" + new + t[m.end():]
    for d in order:
        ds = ["semio-framework-dsl-record", "semio-framework-dsl-record-derive", "semio-framework-pack-json", "semio-framework-value", "semio-framework-value-derive"] + [NAME(x) for x in DEPS[d]] + (["serde"] if serde else [])
        block = f'[[package]]\nname = "{NAME(d)}"\nversion = "0.1.0"\ndependencies = [\n' + "".join(f' "{x}",\n' for x in sorted(ds)) + "]\n\n"
        names = [(m.start(), m.group(1)) for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"', t)]
        pos = next(p for p, n in names if n > NAME(d))
        t = t[:pos] + block + t[pos:]
    w(path, t)
lock(E + "/Cargo.lock", True)
lock("✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock", "serde" in re.search(r'name = "semio-s-artifact-norm-en1998-model"\nversion = "0.1.0"\ndependencies = \[\n(.*?)\]', r("✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock"), re.S).group(1))
lock("✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock", False)
lock("🌎️hub/Cargo.lock", False)
SC = E + "/📦️packages/🦀️rust/📜️script.ts"
sc = r(SC)
tail = '"semio-s-artifact-norm-en1998-model-typescript",'
assert sc.count(tail) == 1
w(SC, sc.replace(tail, tail + "".join(f'"{NAME(d)}",' for d in order), 1))
