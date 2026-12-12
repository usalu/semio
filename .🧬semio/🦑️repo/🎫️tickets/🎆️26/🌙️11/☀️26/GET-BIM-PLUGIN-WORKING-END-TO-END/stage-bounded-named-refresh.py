"""📌️ Stage the bounded partial snapshot implementation as reviewable hunks."""
from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
import json

root = Path.cwd()
ticket = Path(__file__).parent
base = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot")
owner = base / "⏩️advance/🟦️.ts"
current = (root / owner).read_text()
start = current.index('/** 📌️ Advances only explicitly hash-pinned')
end = current.index('/** ⏩️ Advances the persistent snapshot', start)
original = current[:start] + current[end:]
original = original.replace('import {namedSnapshotBudgetV1,type NamedSnapshotBudgetV1} from "../📌️named/🟦️.ts";\n', '').replace('import namedPolicy from "../📌️named/🔣️.json" with {type:"json"};\n', '').replace('import type {BigIntStats} from "node:fs";\n', '')
expanded = 'appendFileSync,chmodSync,closeSync,constants,copyFileSync,existsSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,realpathSync,renameSync,rmSync,statfsSync,statSync,symlinkSync,utimesSync,writeFileSync'
prior = 'appendFileSync,constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync'
if original.count(expanded) != 1:
    raise SystemExit('Exact snapshot import preimage required')
original = original.replace(expanded, prior)
if 'NamedSnapshotBudgetV1' in original or 'snapshotRefreshNamedV1' in original:
    raise SystemExit('Unexpected named refresh references outside staged hunk')
patch = list(unified_diff(original.splitlines(keepends=True), current.splitlines(keepends=True), fromfile='a/'+str(owner), tofile='b/'+str(owner)))
files = sorted(p for p in (root / base / '📌️named').rglob('*') if p.is_file())
expected = {'🔣️.json','🟦️.ts','🧬️schema/🔣️.json','🧪️tests/🔣️.json','🧪️tests/🟦️.test.ts','🧪️tests/fixture.ts'}
if {str(p.relative_to(root / base / '📌️named')) for p in files} != expected:
    raise SystemExit('Unexpected peer files in named refresh directory')
for path in files:
    relative = path.relative_to(root)
    patch.extend(unified_diff([], path.read_text().splitlines(keepends=True), fromfile='/dev/null', tofile='b/'+str(relative)))
(ticket / 'browser-bounded-named-refresh.patch').write_text(''.join(patch))
print(json.dumps({'owner':str(owner),'ownerSha256':sha256(current.encode()).hexdigest(),'revertedSha256':sha256(original.encode()).hexdigest(),'files':{str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in files},'patch':str(ticket / 'browser-bounded-named-refresh.patch')}))
