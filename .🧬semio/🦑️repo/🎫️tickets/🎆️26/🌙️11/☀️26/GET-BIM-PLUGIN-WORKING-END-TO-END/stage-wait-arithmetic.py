import difflib
import hashlib
import json
from pathlib import Path

root = Path.cwd()
base = root / '🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity'
changes = {
    '🎫️gate/🟦️.ts': [
        (' const lane=evaluation.laneMegabytes??0,charge=evaluation.chargedMegabytes??0,rest=available-lane-charge-evaluation.floorMegabytes-evaluation.unrealizedMegabytes-evaluation.headroomMegabytes,show=(name:"waitingLane"|"waitingCharge"|"waitingBudget",megabytes:number)=>megabytes===0?"":formatHostCapacityV1(language,name,{megabytes});\n return Object.freeze({lane:show("waitingLane",lane),charge:show("waitingCharge",charge),budget:show("waitingBudget",rest)});',
         ' const rest=available-evaluation.floorMegabytes-evaluation.unrealizedMegabytes-evaluation.headroomMegabytes;\n return Object.freeze({lane:"",charge:"",budget:rest===0?"":formatHostCapacityV1(language,"waitingBudget",{megabytes:rest})});')],
    '🎫️gate/🚪️selection/notice.rs': [
        ('budget: (full["binding"] == "budget").then(|| available - floor - held - number(full, "headroomMegabytes")),',
         'budget: { let adjustment = available - floor - held - number(full, "headroomMegabytes"); (adjustment != 0.).then_some(adjustment) },')],
    '🧬️schema/🔣️.json': [
        (' - {megabytes} MB unavailable under the managed budget', ' - {megabytes} MB admission adjustments'),
        (' - {megabytes} MB im verwalteten Budget nicht verfügbar', ' - {megabytes} MB Zulassungskorrekturen')],
}
out = []
for name, replacements in changes.items():
    file = base / name
    before = file.read_text()
    after = before
    for old, new in replacements:
        if after.count(old) != 1:
            raise SystemExit(f'preimage mismatch: {name}')
        after = after.replace(old, new, 1)
    rel = file.relative_to(root).as_posix()
    out.extend(difflib.unified_diff(before.splitlines(True), after.splitlines(True), fromfile='a/'+rel, tofile='b/'+rel))
    print(hashlib.sha256(before.encode()).hexdigest(), rel)
destination = Path(__file__).with_name('capacity-wait-arithmetic.patch')
destination.write_text(''.join(out))
fixture = json.loads(Path(__file__).with_name('capacity-wait-arithmetic.json').read_text())
for case in fixture:
    adjusted = case['available'] - case['floor'] - case['held'] - case['headroom']
    assert adjusted == case['adjustment']
    assert case['available'] - case['floor'] - case['held'] - adjusted - case['taken'] == case['spare']
print('independent arithmetic cases:', len(fixture))
