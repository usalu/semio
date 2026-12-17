"""🎬 Require source-qualified Draw browser completion before guarded activation."""

import difflib
import hashlib
import json
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
path = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🟦️.ts')
data = path.read_bytes()
assert hashlib.sha256(data).hexdigest() == 'cb7418272b7eb6d8547078fd41230fcf920355bb51d4ac0f1307cdf014a82180'
source = data.decode()
candidate = source

def change(old, new):
    """🎯 Refuse a moved or ambiguous splice before writing the candidate."""
    global candidate
    assert candidate.count(old) == 1
    candidate = candidate.replace(old, new, 1)

change(' const identity={version:1 as const,',
       ''' const guardedDraw=request.guardedStage!==undefined;
 if(guardedDraw&&(request.renderer!=="react"||profile!=="prototype"||(variant!=="s"&&variant!=="draw")||!selected.has("draw")))throw Error("Exact guarded Draw activation required");
 const identity={version:1 as const,''')
change(' const sourcing=variant==="sourcing";',
       ''' const sourcing=variant==="sourcing",completionIds=sourcing?[...selected]:guardedDraw?["draw"]:[];
 if(guardedDraw&&session.plugins.filter(row=>row.pluginId==="draw").length!==1)throw Error("Exact guarded Draw session required");''')
change(' if(!preparedActivationCompleteV1(', ''' if(guardedDraw&&(!healthy.prepared.includes("draw")||facts.find(row=>row.pluginId==="draw")?.sourceVerdict?.kind!=="current"))throw Error("Complete current Draw browser model required");
 if(!preparedActivationCompleteV1(''')
change('throw Error("Complete current CAD held boot required");', 'throw Error(`Complete current ${variant} held boot required`);')
change('if(group)await publishPreparedActivatedExtensionV1(', 'if(group&&completionIds.includes(row.pluginId))await publishPreparedActivatedExtensionV1(')
change(' if(!sourcing)receipt=await publish();\n else{const rows=[...selected].map', ' if(!completionIds.length)receipt=await publish();\n else{const rows=completionIds.map')
policy = path.with_name('🧬️held-policy.json')
policy_bytes = policy.read_bytes()
assert hashlib.sha256(policy_bytes).hexdigest() == '643eb2bc8f07598ed534cdf014745c59b675988432d96603389f04bacc7e74c2'
contract = json.loads(policy_bytes)
rules = contract['definitions']['Policy']['const']
for key in ('completeBootVariants','completeCurrentVariants'):
    assert 'draw' not in rules[key]
    rules[key].append('draw')
scenario = json.dumps(contract,ensure_ascii=False,indent=2)+'\n'
if '--source' in sys.argv:
    sys.stdout.write(candidate)
elif '--policy' in sys.argv:
    sys.stdout.write(scenario)
else:
    files = [(path,source,candidate),(policy,policy_bytes.decode(),scenario)]
    (ticket/'guarded-draw-activation-dec12.patch').write_text(''.join(
        ''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(file),tofile='b/'+str(file)))
        for file,before,after in files))
