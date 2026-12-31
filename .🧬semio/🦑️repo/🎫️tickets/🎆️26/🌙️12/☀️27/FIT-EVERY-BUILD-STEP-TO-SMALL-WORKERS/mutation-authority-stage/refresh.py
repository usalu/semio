"""🔁️ Makes the stage mutation-authority-has-a-file-per-root-stage whole again from live's present text: the taxonomy edit, the generated
authority files (from the stage's generator, compared with its independent Python oracle), the comparison with live's projection file and
stage.json. Reads live, writes only the stage and a scratch folder. Usage: nice python3 -I refresh.py  (walks the checkout twice, minutes)."""
import hashlib, json, os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
R = HERE[: HERE.index("/.🧬semio/")]
S = os.path.expanduser("~/.local/share/semio/mutation-authority-has-a-file-per-root-stage")
D = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/"
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
TAXONOMY, OLD, FILES = L + "🔣️taxonomy.json", D + "🔣️mutation-authority.json", D + "🗂️mutation-authority"
sys.dont_write_bytecode = True
sys.path.insert(0, HERE)
from edit_taxonomy import edit

read = lambda path: open(path, encoding="utf-8").read()
sha = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest()
previous = json.loads(read(S + "/stage.json")) if os.path.isfile(S + "/stage.json") else {"bases": {}}

moved = []
for folder, _, names in os.walk(S + "/base"):
    for name in names:
        path = os.path.relpath(os.path.join(folder, name), S + "/base")
        if path not in (TAXONOMY, OLD) and sha(S + "/base/" + path) != sha(R + "/" + path):
            moved.append(path)
open(S + "/tree/" + TAXONOMY, "w", encoding="utf-8").write(edit(read(R + "/" + TAXONOMY)))
os.makedirs(os.path.dirname(S + "/base/" + TAXONOMY), exist_ok=True)
shutil.copyfile(R + "/" + TAXONOMY, S + "/base/" + TAXONOMY)

scratch = tempfile.mkdtemp(prefix="mutation-authority-")
module = read(S + "/tree/" + D + "🗂️mutation-authority-index/🟦️.ts")
swaps = {
    '"../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"': json.dumps(R + "/🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts", ensure_ascii=False),
    '"../🗂️schema-index/🟦️.ts"': json.dumps(R + "/" + D + "🗂️schema-index/🟦️.ts", ensure_ascii=False),
    'join(import.meta.dirname, "../🧬️schema/🔣️.json")': json.dumps(S + "/tree/" + D + "🧬️schema/🔣️.json", ensure_ascii=False),
}
for old, new in swaps.items():
    assert module.count(old) == 1, old
    module = module.replace(old, new)
open(scratch + "/index.ts", "w", encoding="utf-8").write(module)
open(scratch + "/run.ts", "w", encoding="utf-8").write('import { mutationAuthorityFilesV1 } from "./index.ts";\nprocess.stdout.write(JSON.stringify(Object.fromEntries(mutationAuthorityFilesV1(process.argv[2]).map((file) => [file.path, file.text]))));\n')
made = json.loads(subprocess.run([os.path.expanduser("~/.local/bin/bun"), scratch + "/run.ts", R], cwd=scratch, check=True, stdout=subprocess.PIPE, env={**os.environ, "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"}).stdout)
oracle = json.loads(subprocess.run([sys.executable, "-I", S + "/tree/" + D + "🧪️tests/🗂️mutation-authority-shards/🐍️.py", R, FILES], check=True, capture_output=True).stdout)
shutil.rmtree(scratch)
differ = sorted(path for path in set(made) | set(oracle) if made.get(path) != oracle.get(path))
assert not differ, ("generator and oracle differ", differ[:5])

shutil.rmtree(S + "/tree/" + FILES, ignore_errors=True)
os.makedirs(S + "/tree/" + FILES)
for path, text in made.items():
    open(S + "/tree/" + path, "w", encoding="utf-8").write(text)

today = json.loads(read(R + "/" + OLD))
common = json.loads(made[FILES + "/🔣️.json"])
shards = [json.loads(text) for path, text in made.items() if path != FILES + "/🔣️.json"]
for key in ("sourceFilename", "descriptorFilename", "mutationCollection", "mutationPayloadFacet"):
    assert common[key] == today[key], key
for key in ("mutationDomainOwners", "mutationAggregateSources"):
    merged = {shard["root"]: shard[key] for shard in shards if shard[key] is not None}
    assert json.dumps(merged, sort_keys=True) == json.dumps(today[key], sort_keys=True), ("shards differ from live's projection", key, sorted(set(today[key]) ^ set(merged)))

tree = []
for folder, _, names in os.walk(S + "/tree"):
    tree += [os.path.relpath(os.path.join(folder, name), S + "/tree") for name in names if not name.startswith("._")]
bases = {}
for path in sorted(tree):
    if os.path.isfile(R + "/" + path):
        bases[path] = sha(S + "/base/" + path)
    else:
        bases[path] = None
bases[OLD] = sha(R + "/" + OLD)
json.dump({"version": 1, "id": "mutation-authority-has-a-file-per-root", "lane": "agent", "title": "The mutation derive reads one common file and one shard per mutation root: a taxonomy entry for one root no longer makes every crate with mutations stale. Rust inputs and repo tool files (offload planner). Native inputs: none", "after": [], "bases": bases, "deletes": [OLD]}, open(S + "/stage.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
registered = sum(shard["mutationDomainOwners"] is not None for shard in shards), sum(shard["mutationAggregateSources"] is not None for shard in shards)
print(len(shards), "shards;", registered[0], "roots with domains;", registered[1], "aggregates with component sources;", len(tree), "files in tree; equal to live's projection", sha(R + "/" + OLD)[:12])
print("bases that moved on live (merge by hand):", moved or "none")
