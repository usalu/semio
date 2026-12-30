"""📐 Reconcile a protocol roster fix against pinned current sources."""

import difflib
import hashlib
from pathlib import Path

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
ROOT = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica")
PROTOCOL = ROOT / "📶️protocol/🟦️.ts"
TEST = ROOT / "🧪️tests/📶️protocol-cache.ts"
VECTORS = ROOT / "🧪️tests/🧫️fixtures/📶️roster.json"
MODEL = ROOT / "🧪️tests/📶️roster.py"
PINS = {PROTOCOL: "bc542c214ab96fc5738a3d52f66f901a9973770983604f1027b69a58ca04c107",
        TEST: "afff58f4a7dc3841f3e7ec261fd2ed8c0558d2cdd7304f1492544928374d8c05",
        VECTORS: "24a2316debabc9480e9c3b037c567981d3f8819fd73f526efa3a749a601f7d05",
        MODEL: "2a3e4312a2b25ee7b1a078d5dbad91f49c3502d04ca27bc696ee88ccc1d86715"}


def base(path):
    """🔏 Read the exact reviewed version before assembling a patch."""
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != PINS[path]:
        raise ValueError(f"{path}: reviewed base moved")
    return raw.decode()


def replace(source, old, new):
    """🧩 Refuse changed or ambiguous patch anchors."""
    if source.count(old) != 1:
        raise ValueError(f"unmatched source anchor: {old}")
    return source.replace(old,new)


def main():
    """📦 Prepare review-only TypeScript and the matching existing test updates."""
    original = base(PROTOCOL)
    test, vectors, model = base(TEST), base(VECTORS), base(MODEL)
    read = (TICKET / "protocol-retirement-candidate.txt").read_text()
    revised = replace(original, "import {mkdir,", "import {lstat,mkdir,")
    revised = replace(revised, 'import {join} from "node:path";',
                      'import {join} from "node:path";\nimport {readRetirementV1} from "../../🩺️attest/🟦️.ts";')
    revised = replace(revised, "with `retired.json`, `parked` with `parked.json`, `active` otherwise.", "with a retirement in force, `parked` with a park marker, `unknown` when evidence cannot be read, and `active` otherwise.")
    revised = replace(revised, 'export type RosterStateV1="active"|"parked"|"retired";', 'export type RosterStateV1="active"|"parked"|"retired"|"unknown";')
    start = revised.index("/** 📋️ Reads the roster state")
    end = revised.index("/** 🛗️ The lift gate", start)
    revised = revised[:start] + read + "\n" + revised[end:]
    revised = replace(revised, 'return state==="active"||protocol!==null&&protocol>=REPLICA_PROTOCOL_V1;',
                      'return state!=="unknown"&&(state==="active"||protocol!==null&&protocol>=REPLICA_PROTOCOL_V1);')
    revised = replace(revised, 'const origins=(await readdir(base).catch(()=>[] as string[])).filter(origin=>origin!==own&&!origin.startsWith("."));',
                      'const listed=await readdir(base).catch(()=>null);\n if(listed===null)return 1;\n const origins=listed.filter(origin=>origin!==own&&!origin.startsWith("."));')
    revised = replace(revised, 'if(await rosterStateOfV1(storeRoot,origin)!=="active")return undefined;',
                      'const state=await rosterStateOfV1(storeRoot,origin);\n  if(state==="unknown")return 1;\n  if(state==="retired")return undefined;')
    test_revised = replace(test, 'if(state.state==="retired")writeFileSync(join(directory,"retired.json"),"{}");',
                          'if(state.state==="retired")writeFileSync(join(directory,"retired.json"),JSON.stringify({version:1,originId:origin,by:origin,hlc:"1798350000000-000000-"+origin,wallMs:1798350000000,reason:"test",retired:true}));')
    revised = replace(revised, "retired and parked origins and origins without a recent attestation are ignored", "confirmed retired origins and origins without a recent attestation are ignored")
    vectors_revised = replace(vectors, "counts only origins whose roster state is active: an origin with retired.json (retired) or parked.json (parked) never holds the fleet back", "counts fresh origins unless retirement is confirmed; a park marker alone is not proof that a reader stopped")
    vectors_revised = replace(vectors_revised, "a parked origin without protocol.json does not count", "a parked origin without an acknowledged fence still counts")
    vectors_revised = replace(vectors_revised, "only retired or parked origins leave the own protocol", "only confirmed retirement exempts a fresh reader")
    vectors_revised = replace(vectors_revised, '"protocol": null, "ageSeconds": 10, "state": "parked"}}, "lowest": 4', '"protocol": null, "ageSeconds": 10, "state": "parked"}}, "lowest": 1')
    vectors_revised = replace(vectors_revised, '"protocol": 3, "ageSeconds": 10, "state": "parked"}}, "lowest": 4', '"protocol": 3, "ageSeconds": 10, "state": "parked"}}, "lowest": 3')
    model_revised = replace(model, 'row.get("state","active")!="active"', 'row.get("state","active")=="retired"')
    patch = "".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),f"a/{p}",f"b/{p}"))
                    for p,a,b in [(PROTOCOL,original,revised),(TEST,test,test_revised),(VECTORS,vectors,vectors_revised),(MODEL,model,model_revised)])
    with (OUTPUT / "protocol-retirement-v2.patch").open("x") as stream:
        stream.write(patch)
    canonical = (ROOT.parent / "🩺️attest/🟦️.ts").resolve()
    scratch = replace(revised, '"../../🩺️attest/🟦️.ts"', f'"{canonical}"')
    with (OUTPUT / "pr2.ts").open("x") as stream:
        stream.write(scratch)
    scratch_test = replace(test_revised, '"../📶️protocol/🟦️.ts"', '"./pr2.ts"')
    scratch_test = scratch_test.replace('join(import.meta.dirname,"🧫️fixtures","📶️roster.json")', 'join(import.meta.dirname,"pr2-roster.json")')
    scratch_test = replace(scratch_test, '["python3","-I",join(import.meta.dirname,"📶️roster.py"),join(import.meta.dirname,"pr2-roster.json")]', '["repo","tools","exec","--light","python","--","-I",join(import.meta.dirname,"pr2-roster.py"),join(import.meta.dirname,"pr2-roster.json")]')
    scratch_test = scratch_test.replace('process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()', 'import.meta.dirname')
    for name,value in [("pr2-roster.json",vectors_revised),("pr2-roster.py",model_revised),("pr2.test.ts",scratch_test)]:
        with (OUTPUT / name).open("x") as stream:
            stream.write(value)
    print("patchSha256", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main()
