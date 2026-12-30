"""🔎 Review the v loader against current live bytes."""
import difflib, hashlib, json
from pathlib import Path
ticket = Path(__file__).parent
root = ticket.parents[6]
stage = ticket / '🗑️generated/z/06'
data = json.loads((stage / 'stage.json').read_text())
path = next(k for k in data['objects'] if k.endswith('📥️document-load-effects/🟦️.ts'))
live = (root / path).read_text()
digest = lambda s: hashlib.sha256(s.encode()).hexdigest()
assert digest(live) == '91c1ad4fd1f35258e9f562422d2c26c09d1dde468f62d6a772e451631de1a573'
result = live
for call in ['settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current)', '\n      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current)']:
    assert result.count(call) == 1
    result = result.replace(call, call[:-1] + ', "file")')
overlay = (stage / 'objects' / data['objects'][path]).read_text()
next_text = (Path.home() / '.sbct/next' / path).read_text()
patch = ''.join(difflib.unified_diff(live.splitlines(True), result.splitlines(True), fromfile='current-live/'+path, tofile='proposed/'+path))
text = f'''# Renderer loader drift, 14:49

## `{path}`

Plan z prior live SHA-256 `{data['bases'][path]}`; current live SHA-256 `{digest(live)}`; plan z proposed SHA-256 `{digest(overlay)}`; current NEXT SHA-256 `{digest(next_text)}`; new proposed SHA-256 `{digest(result)}`.

Neither file-subject fourth argument has landed in current live. Retain the path and rebase its two exact additions onto current live. Live additionally introduces an inline terminal-fault notice and suppresses the outer catch for that same fault. This exact two-call rebase leaves the new inline notice unchanged; therefore it does not establish file-specific wording for that newly introduced path. All live bytes outside the two calls are preserved and that semantic gap needs owner review. Preserve all live changes; taking the stale z object would undo them. No live source or plan was changed. Recheck the live hash before applying.

```diff
{patch.rstrip()}
```
'''
(ticket / 'renderer-loader-drift-1449.md').write_text(text)
