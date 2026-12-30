"""🔎 Review current renderer drift against the pinned u stage."""
import difflib, hashlib, json
from pathlib import Path

ticket = Path(__file__).parent
repo = ticket.parents[6]
stage = ticket / '🗑️generated/u/06'
data = json.loads((stage / 'stage.json').read_text())
targets = ['📥️document-load-effects/🟦️.ts', '📥️invocation-frames/🟦️.ts', '🔗️channel-adapter/🟦️.ts']
hashof = lambda value: hashlib.sha256(value.encode()).hexdigest()
report = ['# Renderer drift review, plan u', '', 'Live content is preserved except for the exact prior reviewed BIM additions. Recheck all live hashes before use.']
for suffix in targets:
    path = next(k for k in data['objects'] if k.endswith(suffix))
    prior = data['bases'][path]
    carry = data['objects'][path]
    old = (stage / 'objects' / carry).read_text()
    overlay = hashof((Path.home() / '.sbct/live-merge' / path).read_text())
    next_hash = hashof((Path.home() / '.sbct/next' / path).read_text())
    live = (repo / path).read_text()
    if suffix.startswith('📥️document'):
        proposed = live
        for token in ['settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current)', 'settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current)']:
            assert proposed.count(token) == 1
            proposed = proposed.replace(token, token[:-1] + ', "file")')
    elif suffix.startswith('📥️invocation'):
        marker = '/** 📋️ Restores the clipboard fragment'
        block = old[old.index('const documentGenerationByInstance'):old.index(marker)]
        assert 'const documentGenerationByInstance' not in live and live.count(marker) == 1
        proposed = live.replace(marker, block + marker)
    else:
        a = 'noteGuestIngressV1, performContextMenu, performInvocation'
        b = a + ', documentReplacingLoadV1'
        c = 'loadAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).loadDocumentArchive(archive, signal, progress),'
        d = 'loadAppDocumentArchive: (instanceId, archive, signal, progress) => documentReplacingLoadV1(instanceId, () => requireChannel(instanceId).loadDocumentArchive(archive, signal, progress)),'
        assert live.count(a) == live.count(c) == 1
        proposed = live.replace(a,b).replace(c,d)
    patch = ''.join(difflib.unified_diff(live.splitlines(True), proposed.splitlines(True), fromfile='current-live/'+path, tofile='proposed/'+path))
    report += ['', f'## `{path}`', '', f'Prior live SHA-256 `{prior}`; current live SHA-256 `{hashof(live)}`; reviewed overlay SHA-256 `{overlay}`; current NEXT SHA-256 `{next_hash}`; proposed SHA-256 `{hashof(proposed)}`.', '', f'Plan u carried object SHA-256 `{carry}`.', '', '```diff', patch.rstrip(), '```']
(ticket / 'renderer-live-drift-1407.md').write_text('\n'.join(report)+'\n')
