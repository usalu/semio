"""🔎 Review the v loader against current live bytes."""
import difflib, hashlib, json
from pathlib import Path
ticket = Path(__file__).parent
root = ticket.parents[6]
stage = ticket / '🗑️generated/w/06'
data = json.loads((stage / 'stage.json').read_text())
path = next(k for k in data['objects'] if k.endswith('📥️document-load-effects/🟦️.ts'))
live = (root / path).read_text()
digest = lambda s: hashlib.sha256(s.encode()).hexdigest()
assert digest(live) == 'bc00707313b1dd058d48f7e7b9f823056bf3e01193118801cd7a082622acde33'
result = live
for call in ['settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current)', 'settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current)']:
    assert result.count(call) == 1
    result = result.replace(call, call[:-1] + ', "file")')
overlay = (stage / 'objects' / data['objects'][path]).read_text()
next_text = (Path.home() / '.sbct/next' / path).read_text()
patch = ''.join(difflib.unified_diff(live.splitlines(True), result.splitlines(True), fromfile='current-live/'+path, tofile='proposed/'+path))
text = f'''# Renderer loader drift, 14:22

## `{path}`

Plan w prior live SHA-256 `{data['bases'][path]}`; current live SHA-256 `{digest(live)}`; plan w proposed SHA-256 `{digest(overlay)}`; current NEXT SHA-256 `{digest(next_text)}`; new proposed SHA-256 `{digest(result)}`.

Neither file-subject fourth argument has landed in current live. Retain the path and rebase its two exact additions onto current live. The latest live changes add picture selection custody and resizing flow, and replace unconfirmed pick handling with a distinct error and deduplicated notices. Preserve all those changes; taking the stale w object would undo them. No live source or plan was changed. Recheck the live hash before applying.

```diff
{patch.rstrip()}
```
'''
(ticket / 'renderer-loader-drift-1422.md').write_text(text)
