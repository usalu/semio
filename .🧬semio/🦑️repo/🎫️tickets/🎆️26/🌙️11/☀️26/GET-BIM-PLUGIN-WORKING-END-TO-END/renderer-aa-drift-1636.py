"""🔎 Prove and rebase independent live changes onto the aa renderer objects."""
import difflib, hashlib, json
from pathlib import Path
ticket = Path(__file__).parent
root = ticket.parents[6]
stage = ticket / '🗑️generated/aa/06'
data = json.loads((stage / 'stage.json').read_text())
sha = lambda s: hashlib.sha256(s.encode()).hexdigest()
targets = ['🚀️program-dispatch/🟦️.ts','✍️input-views/🟦️.tsx']
report = ['# Plan aa renderer rebase', '', 'Read-only proposal; verify source hashes and dependencies again before staging.']
for suffix in targets:
    path = next(k for k in data['objects'] if k.endswith(suffix))
    live = (root / path).read_text()
    original = (stage / 'objects' / data['objects'][path]).read_text()
    if suffix.startswith('🚀️'):
        edits = [
            ('import { browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";', 'import { commandHostIngressAvailableV1 } from "../../../📨️program-invocation/required-host-ingress.ts";\nimport { browserInvocationDefinitionV1, browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";'),
            ('        const currentOwner = isCurrentEffectOwner(actionOwner);', '        if (!commandHostIngressAvailableV1(browserInvocationDefinitionV1(invocation, targetSession), null)) {\n          return refuse("not-applied", "command host ingress is unavailable");\n        }\n        const currentOwner = isCurrentEffectOwner(actionOwner);'),
        ]
        expected = '42f9f8ad8dc736c0bff64f1f4b838ae5838ce94aa9ebb02faed99f894e22f2f2'
    else:
        edits = [
            ('component.kind === "number" ? uiNumberLocaleText', 'component.kind === "number" && i18n.language ? uiNumberLocaleText'),
            ('role={provider ? "combobox" : undefined}', 'role={component.kind === "number" ? "spinbutton" : provider ? "combobox" : undefined}'),
            ('{ role: "spinbutton", "aria-valuenow": value.trim()', '{ "aria-valuenow": value.trim()'),
        ]
        expected = 'f68836353d5c8faf8eba2abaecd98047a6634679e2fe12a007583dd082dbdd9e'
    assert sha(live) == expected
    reverse = live
    for before, after in reversed(edits):
        assert reverse.count(after) == 1
        reverse = reverse.replace(after, before)
    assert sha(reverse) == data['bases'][path]
    proposed = original
    for before, after in edits:
        assert proposed.count(before) == 1
        proposed = proposed.replace(before, after)
    difference = ''.join(difflib.unified_diff(live.splitlines(True), proposed.splitlines(True), fromfile='current-live/'+path, tofile='proposed/'+path))
    report += ['',f'## `{path}`','',f'Prior live SHA-256 `{data["bases"][path]}`; current live SHA-256 `{sha(live)}`; aa proposed SHA-256 `{data["objects"][path]}`; new proposed SHA-256 `{sha(proposed)}`. Reversing only the concurrent edits reproduces the exact prior live digest.','', '```diff',difference.rstrip(),'```']
(ticket / 'renderer-aa-drift-1636.md').write_text('\n'.join(report)+'\n')
