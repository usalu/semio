"""A generation that any live link leads into stays: the dependency collectors read the links of the checkout and of the lanes beside it. Stands alone, before apply.py.
Checks by default (copies in staged/); writes the live tree only with --apply."""
import json, sys, pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "bun.lock").exists())
DEPENDENCIES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/"
CONSUMERS = DEPENDENCIES + "🔗️consumers/🟦️.ts"
CONSUMERS_SCHEMA = DEPENDENCIES + "🔗️consumers/🧬️schema/🔣️.json"
CONSUMERS_CASES = DEPENDENCIES + "🔗️consumers/🧪️tests/🔣️.json"
CONSUMERS_ORACLE = DEPENDENCIES + "🔗️consumers/🧪️tests/🐍️.py"
CONSUMERS_TESTS = DEPENDENCIES + "🔗️consumers/🧪️tests/🟦️.ts"
files = {}


def read(path):
    return files.get(path) or (ROOT / path).read_text()


def once(path, anchor, new):
    text = read(path)
    if text.count(anchor) != 1:
        sys.exit(f"{path}: anchor found {text.count(anchor)} times: {anchor[:80]}")
    files[path] = text.replace(anchor, new)


def holders():
    part = HERE / "holders"
    once(CONSUMERS_SCHEMA, '"Pending": {', '"Holders": {"const": {"nested": ["s", "c"], "stampSuffix": ".linked.json", "endpoint": "node_modules"}},\n    "Pending": {')
    once(CONSUMERS, 'import { refuseCachingV1 } from', 'import {checkoutShortParentV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";\nimport { refuseCachingV1 } from')
    once(CONSUMERS, "/** 📌️ Reads what every consumer of the store pins,", (part / "scan.ts").read_text() + "\n/** 📌️ Reads what every consumer of the store pins,")
    once(CONSUMERS, "const plan=planDependencyConsumerPinsV1(registry.consumers.map(row=>observeDependencyConsumerV1(storeRoot,row.id,row.value))),closure=new Set([...plan.bound,...announced]),pending=[...closure];",
         "const linked=readDependencyLinkedKeysV1(storeRoot,registry.consumers.map(row=>row.value));\n if(linked===undefined)return undefined;\n const plan=planDependencyConsumerPinsV1(registry.consumers.map(row=>observeDependencyConsumerV1(storeRoot,row.id,row.value))),closure=new Set([...plan.bound,...announced,...linked]),pending=[...closure];")
    once(CONSUMERS_CASES, '    "ids": [', '    "holders": ' + json.dumps(json.loads((part / "cases.json").read_text()), ensure_ascii=False) + ',\n    "ids": [')
    once(CONSUMERS_ORACLE, "data = json.load(sys.stdin)\n", "data = json.load(sys.stdin)\n" + (part / "walk.py").read_text())
    once(CONSUMERS_TESTS, "const ajv=new Ajv(", (part / "test.ts").read_text() + "\nconst ajv=new Ajv(")
    once(CONSUMERS_TESTS, "dependencyConsumerNeutralRootV1,", "dependencyConsumerNeutralRootV1,readDependencyLinkedKeysV1,")
    once(CONSUMERS_TESTS, 'readlinkSync,' if "readlinkSync," in read(CONSUMERS_TESTS) else "readFileSync,", "readFileSync,realpathSync,")
    once(CONSUMERS_TESTS, 'import {join} from "node:path";', 'import {dirname,join} from "node:path";\nimport {checkoutShortParentV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";')
    files[DEPENDENCIES + "🚦️concurrent/🧪️tests/live-links.test.ts"] = (part / "live-links.test.ts").read_text()
    json.loads(files[CONSUMERS_SCHEMA]), json.loads(files[CONSUMERS_CASES])


holders()
apply = "--apply" in sys.argv
for number, (path, text) in enumerate(files.items()):
    target = ROOT / path if apply else HERE / "staged" / f"{number:02d}-{pathlib.Path(path).name}"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)
print(f"{len(files)} files {'written' if apply else 'checked, copies in staged/'}")
