"""🧾️ Two counts over the crates of a crates.txt of crate-folder.py, by reading only. (1) Which crates read the mutation authority, before the split
(every crate that mounts a source deriving MutationLeaf or Mutations) and after it (only those below the root asked about). (2) Which single files
many crates read at build time through include!, include_str!, include_bytes! or a build script, times their distinct contents of the last 14 days
in the store's journal. Usage, from the checkout root: nice python3 -I who-reads-what.py <crates.txt> <output.json>"""
import collections, glob, hashlib, importlib.util as iu, json, os, re, sys, time

sys.dont_write_bytecode = True
sys.setrecursionlimit(9999)
LIST, OUT = sys.argv[1], sys.argv[2]
sys.argv = ["x"]
spec = iu.spec_from_file_location("rn", glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/rust-names.py")[0])
rs = iu.module_from_spec(spec)
spec.loader.exec_module(rs)
rs.load_cache()
world = rs.World({})
DERIVE = re.compile(r"(?m)^\s*#\[(?:cfg_attr\([^\n]*)?derive\([^)]*\b(?:MutationLeaf|Mutations)\b")
INCLUDE = re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*(concat!\s*\(\s*env!\s*\(\s*"CARGO_MANIFEST_DIR"\s*\)\s*,\s*)?"([^"\n]+)"')
RERUN = re.compile(r'rerun-if-changed=([^"{}\n]+)"')
crates = [line.rstrip("\n").split("\t") for line in open(LIST, encoding="utf8")]
facts, readers, roots_of = {}, collections.defaultdict(set), {}


def of(path):
    if path not in facts:
        try:
            text = open(path, encoding="utf8").read()
        except (OSError, UnicodeDecodeError):
            text = ""
        facts[path] = (bool(DERIVE.search(text)), INCLUDE.findall(text), RERUN.findall(text) if path.endswith("build.rs") or "cargo:rerun" in text else [])
    return facts[path]


began = time.time()
for count, (name, folder) in enumerate(crates, 1):
    for kind, root in world.roots(folder + "/Cargo.toml"):
        if kind not in ("lib", "build", "custom-build"):
            continue
        for source in world.crate(folder + "/Cargo.toml", kind, root)["files"]:
            derives, includes, reruns = of(source)
            if derives and kind == "lib":
                parts = source.split("/")
                if "🧬️mutations" in parts:
                    roots_of.setdefault(name, set()).add("/".join(parts[: len(parts) - parts[::-1].index("🧬️mutations")]))
                else:
                    roots_of.setdefault(name, set()).add("outside " + source)
            for manifest, literal in includes:
                target = os.path.normpath(folder + literal if manifest else os.path.join(os.path.dirname(source), literal))
                readers[target].add(name)
            for literal in reruns:
                readers[os.path.normpath(os.path.join(folder, literal))].add(name)
    build = folder + "/build.rs"
    if os.path.isfile(build):
        for literal in of(build)[2]:
            readers[os.path.normpath(os.path.join(folder, literal))].add(name)
    if count % 500 == 0:
        print(count, round(time.time() - began), "s", file=sys.stderr, flush=True)

gltf = next((root for roots in roots_of.values() for root in roots if "/🧊️gltf/" in root and root.endswith("🧬️schema/🧬️mutations")), None)
authority = {"crates": len(crates), "read the projection before": len(roots_of), "gltfRoot": gltf, "read the gltf shard after": sum(gltf in roots for roots in roots_of.values()), "roots": len({root for roots in roots_of.values() for root in roots})}
wanted = {path for path, names in readers.items() if len(names) >= 5 and os.path.isfile(path)}
since = (time.time() - 14 * 86400) * 1000
contents = collections.defaultdict(set)
for segment in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if os.path.getmtime(segment) * 1000 < since:
        continue
    with open(segment, encoding="utf8", errors="replace") as lines:
        for line in lines:
            try:
                row = json.loads(line)
                if int(row["hlc"].split("-")[0]) >= since and row.get("sha256") and row["path"] in wanted:
                    contents[row["path"]].add(row["sha256"])
            except (ValueError, KeyError, TypeError, AttributeError):
                continue
rows = sorted(({"file": path, "crates": len(readers[path]), "contents": len(contents[path]), "product": len(readers[path]) * len(contents[path]), "examples": sorted(readers[path])[:3]} for path in wanted), key=lambda row: (-row["product"], -row["crates"], row["file"]))
json.dump({"authority": authority, "rows": rows}, open(OUT, "w", encoding="utf8"), ensure_ascii=False, indent=1)
print(json.dumps(authority, ensure_ascii=False))
for row in rows[:40]:
    print(row["product"], row["crates"], row["contents"], row["file"])
