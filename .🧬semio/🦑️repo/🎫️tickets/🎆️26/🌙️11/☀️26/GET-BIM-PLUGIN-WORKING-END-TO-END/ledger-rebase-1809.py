from pathlib import Path
from hashlib import sha256
from difflib import unified_diff

ticket = Path(__file__).parent
root = Path.cwd()
path = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts')
old = '4a8b7c07bcbc17ecc540c598cfafcf2a269b78484e2c3c02941dbbf400648c70'
overlay_hash = 'f3ef342ee88d6814aa8eff84220024fd7e41e3ce210ab6bf69af15f3af923618'
live_hash = 'abaab8c10470f6f7e9c34ebe00912271e56126d9d981759cb5ed6dcad6d05db7'
digest = lambda text: sha256(text.encode()).hexdigest()
live = (root / path).read_text()
overlay = (ticket / '🗑️generated/ab/06/objects' / overlay_hash).read_text()
next_text = (Path('/Users/ueli/.sbct/next') / path).read_text()
assert digest(live) == live_hash and digest(overlay) == overlay_hash
edits = [
    ('  const owed: Owed[] = [];\n', '  const owed: Owed[] = [];\n  let head = 0;\n'),
    ('    const next = owed.shift();\n    if (next === undefined) return;\n', '    const next = owed[head];\n    if (next === undefined) return;\n    head += 1;\n    if (head === owed.length) { owed.length = 0; head = 0; }\n    else if (head >= 64 && head * 2 >= owed.length) { owed.splice(0, head); head = 0; }\n'),
    ('pending: () => inFlight || owed.length > 0,', 'pending: () => inFlight || head < owed.length,'),
    ('owed: () => owed.reduce(', 'owed: () => owed.slice(head).reduce('),
]
before = live
for a, b in edits:
    assert before.count(b) == 1
    before = before.replace(b, a, 1)
assert digest(before) == old
proposed = overlay
for a, b in edits:
    assert proposed.count(a) == 1
    proposed = proposed.replace(a, b, 1)
assert 'export function inputRefusalToldV1(' in proposed
assert 'export function inputOriginNotifiesV1(' in proposed
diff = ''.join(unified_diff(live.splitlines(True), proposed.splitlines(True), fromfile='current-live/' + str(path), tofile='proposed/' + str(path)))
report = f'''# Input ledger ab drift 18:09

## `{path}`

Plan ab prior live SHA-256 `{old}`; current live SHA-256 `{live_hash}`; plan ab proposed SHA-256 `{overlay_hash}`; current NEXT SHA-256 `{digest(next_text)}`; new proposed SHA-256 `{digest(proposed)}`.

The exact prior base is recovered by reversing only the four queue-head edits from live; its full SHA-256 matches ab/06's pinned base. The new proposal applies precisely those owner edits to the immutable ab overlay. This preserves the new head-index compaction and per-path queue semantics while retaining the reviewed gesture-refusal additions. The patch below is current live to proposed; no live source was changed.

The proposal retains the exported `inputOriginNotifiesV1` required by live dispatch and `inputRefusalToldV1(entry, code, declared)` and its optional gesture entry state required by the previously reviewed deferred dispatch (`renderer-aa-transition-1641.md`). Those are source-level checks, not a typecheck or runtime acceptance. NEXT has a different ledger digest and is not assumed to be the baseline or this proposal.

```diff
{diff}```
'''
(ticket / 'ledger-drift-1809.md').write_text(report)
print('proposed', digest(proposed), 'next', digest(next_text))
