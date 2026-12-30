"""📐 Reconcile a protocol roster fix against pinned current sources."""

import difflib
import hashlib
from pathlib import Path

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
ROOT = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica")
PROTOCOL = ROOT / "📶️protocol/🟦️.ts"
TEST = ROOT / "🧪️tests/📶️protocol-cache.ts"
PINS = {PROTOCOL: "bc542c214ab96fc5738a3d52f66f901a9973770983604f1027b69a58ca04c107",
        TEST: "afff58f4a7dc3841f3e7ec261fd2ed8c0558d2cdd7304f1492544928374d8c05"}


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
    test = base(TEST)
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
                      'const state=await rosterStateOfV1(storeRoot,origin);\n  if(state==="unknown")return 1;\n  if(state!=="active")return undefined;')
    test_revised = replace(test, 'if(state.state==="retired")writeFileSync(join(directory,"retired.json"),"{}");',
                          'if(state.state==="retired")writeFileSync(join(directory,"retired.json"),JSON.stringify({version:1,originId:origin,by:origin,hlc:"1798350000000-000000-"+origin,wallMs:1798350000000,reason:"test",retired:true}));')
    patch = "".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),f"a/{p}",f"b/{p}"))
                    for p,a,b in [(PROTOCOL,original,revised),(TEST,test,test_revised)])
    with (OUTPUT / "protocol-retirement.patch").open("x") as stream:
        stream.write(patch)
    canonical = (ROOT.parent / "🩺️attest/🟦️.ts").resolve()
    scratch = replace(revised, '"../../🩺️attest/🟦️.ts"', f'"{canonical}"')
    with (OUTPUT / "pr.ts").open("x") as stream:
        stream.write(scratch)
    print("patchSha256", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main()
