#!/usr/bin/env python3
"""🩹️ Applies the gateway triage fixes to the tree it runs in (the build copy during a held build turn)."""
M='🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp'
W=M+'/🏠️workspace/📨️plugin-artifact-channel'
def edit(p,a,b):
    s=open(p,encoding='utf8').read()
    if b in s: return
    assert s.count(a)==1,(p,a); open(p,'w',encoding='utf8').write(s.replace(a,b))
edit(M+'/🧵️bridge/🧪️tests/🔬️quick/🦀️.rs','assert_eq!(gateway_to_shell_count, 18,','assert_eq!(gateway_to_shell_count, 19,')
for name in ['/🔀️extension-router/🧪️tests/🧫️fixtures/🔣️.json','/🔀️extension-router/🧬️schema/headless-evaluation.json']:
    data=open('/Users/ueli/Documents/semio/'+W+name,'rb').read()
    open(W+name,'wb').write(data)
B=W+'/💰️budgets-and-limits/🦀️.rs'
s=open(B,encoding='utf8').read()
start=s.index('/// ⏱️ How long one whole-document load')
end=s.index('pub(super) const DOCUMENT_LOAD_WALL_BUDGET',start)
end=s.index('\n',end)
s=s[:start]+'''/// ⏱️ How long one whole-document load ([`PluginArtifactChannel::load_document_archive`]) may keep polling without
/// further completed work before it cancels itself. A long history folds over many bounded polls (a BIM genesis is
/// ready after about 190 s), so this is longer than one command's [`COMMAND_RESUME_WALL_BUDGET`]; a load that keeps
/// completing work is extended up to the maximum of `archive-load-budget.json`.
#[cfg(not(target_arch = "wasm32"))]
pub(super) const DOCUMENT_LOAD_WALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(210);'''+s[end:]
open(B,'w',encoding='utf8').write(s)
