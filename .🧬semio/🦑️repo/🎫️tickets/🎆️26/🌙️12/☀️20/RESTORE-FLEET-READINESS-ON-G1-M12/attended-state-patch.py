"""🧾 Produce an exact n6 attended-state module and observation hook review diff."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
relative = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon')
source = ticket / '🗑️generated/n6/tree' / relative / '🦀️.rs'
before = source.read_bytes()
text = before.decode()

def change(old, new):
    global text
    if text.count(old) != 1: raise ValueError(f'expected one source site: {old!r}')
    text = text.replace(old, new, 1)

change('#[path = "🌿️git-glue/🦀️.rs"]\n', '#[path = "🧾️attended/🦀️.rs"]\npub mod attended;\n#[path = "🌿️git-glue/🦀️.rs"]\n')
change('        let now = wall_ms();\n        TURNS.fetch_add(1, Ordering::Relaxed);', '        let now = wall_ms();\n        if now >= clock.status { let _ = attended::inspect_unverified(&worktree); }\n        TURNS.fetch_add(1, Ordering::Relaxed);')
module = (ticket / 'attended-state.rs.txt').read_text()
if source.read_bytes() != before: raise ValueError('n6 source changed')
patch = ''.join(difflib.unified_diff(before.decode().splitlines(keepends=True), text.splitlines(keepends=True), fromfile='a/' + str(relative / '🦀️.rs'), tofile='b/' + str(relative / '🦀️.rs')))
patch += ''.join(difflib.unified_diff([], module.splitlines(keepends=True), fromfile='/dev/null', tofile='b/' + str(relative / '🧾️attended/🦀️.rs')))
out = ticket / '🗑️generated'
(out / 'attended-state-n6.patch').write_text(patch)
(out / 'attended-state-n6-base.json').write_text(json.dumps({'baseSha256':hashlib.sha256(before).hexdigest(),'inputSha256':hashlib.sha256(module.encode()).hexdigest(),'patchSha256':hashlib.sha256(patch.encode()).hexdigest()}, indent=2)+'\n')
print('attended-state n6 review patch generated')
