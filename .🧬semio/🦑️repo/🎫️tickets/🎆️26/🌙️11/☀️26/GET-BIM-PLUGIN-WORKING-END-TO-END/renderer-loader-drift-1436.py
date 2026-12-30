"""🔎 Review the v loader against current live bytes."""
import difflib, hashlib, json
from pathlib import Path
ticket = Path(__file__).parent
root = ticket.parents[6]
stage = ticket / '🗑️generated/y/06'
data = json.loads((stage / 'stage.json').read_text())
path = next(k for k in data['objects'] if k.endswith('📥️document-load-effects/🟦️.ts'))
live = (root / path).read_text()
digest = lambda s: hashlib.sha256(s.encode()).hexdigest()
assert digest(live) == '6016f858de0705602f872e44d61d6bfc0fdb175f7766bd35f1d1a331f0a9f939'
result = live
for call in ['settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current)', 'settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current)']:
    assert result.count(call) == 1
    result = result.replace(call, call[:-1] + ', "file")')
overlay = (stage / 'objects' / data['objects'][path]).read_text()
next_text = (Path.home() / '.sbct/next' / path).read_text()
patch = ''.join(difflib.unified_diff(live.splitlines(True), result.splitlines(True), fromfile='current-live/'+path, tofile='proposed/'+path))
text = f'''# Renderer loader drift, 14:36

## `{path}`

Plan y prior live SHA-256 `{data['bases'][path]}`; current live SHA-256 `{digest(live)}`; plan y proposed SHA-256 `{digest(overlay)}`; current NEXT SHA-256 `{digest(next_text)}`; new proposed SHA-256 `{digest(result)}`.

Neither file-subject fourth argument has landed in current live. Retain the path and rebase its two exact additions onto current live. The live change adds abort-aware import-lane waiting and forwards the running signal to the direct import lane. Preserve all live changes; taking the stale y object would undo them. No live source or plan was changed. Recheck the live hash before applying.

```diff
{patch.rstrip()}
```
'''
(ticket / 'renderer-loader-drift-1436.md').write_text(text)
