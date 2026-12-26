#!/usr/bin/env python3
"""🪟️ The gateway half of design B with its three corrections: runs gateway-window/apply.py and adds, 🌉️mcp only,
python3 apply.py --root <tree> [--check]. The tree needs design B's store and guest (load window, window-read-refusal), else nothing is written.
1. A windowed guest is checked after loading by the part `records` and its revision digest, not by `files`, which it refuses.
2. Reads of files and past states of a windowed guest are refused by the guest and repeated after one whole load (gateway-window's repeat);
   that whole load is checked like every other.
3. Heads: no change. The guest adds its window's omitted counts (history_head_state_at), so the courier's whole-log counts are answered.
4. The laws of every operations-table row and of the window not growing."""
import os, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
root = args[args.index('--root') + 1]
M = '🧰️framework/🛍️products/💻️os/🔨️modules/'
W = M + '🌉️mcp/'
ROUTING = W + '🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs'
LAWS = W + '🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🪟️history-window/🦀️.rs'
FIXTURE = W + '🏠️workspace/🧪️tests/🧫️fixtures/history-window-operations.json'
def read(path): return open(path, encoding='utf8').read()
def tree(path): return read(os.path.join(root, path))
missing = [name for name, path, text in (
    ('the load window of the store', M + '🏪️store/🚪️io/📝️text/🪟️load-window/🦀️.rs', 'pub async fn load_window'),
    ('the windowed `files` refusal of the guest', M + '🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs', '"files" if self.stores.store.history_windowed()'),
    ('the `records` part of the guest', M + '🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs', '"records" =>'),
) if not os.path.exists(os.path.join(root, path)) or text not in tree(path)]
if missing: sys.exit('the tree lacks ' + ', '.join(missing))
EDITS = [
    ('require_reopened_history(channel, instance, &document.spr, scope)', 'require_reopened_history(channel, instance, &document.spr, window_spr.as_deref(), scope)'),
    ('''fn require_reopened_history(channel: &mut PluginArtifactChannel, instance: u32, stored: &[u8], scope: &ActivationScope) -> Result<(), Fault> {
    let (_, reopened) = channel.read_artifact_pair_scoped(instance, scope)?;
    if history_identity(&reopened)? == history_identity(stored)? {
        return Ok(());
    }''', '''/// A guest opened by a load window refuses its files, so it answers the records after that window, which count only when the revision
/// digest of the joined history is the guest's own.
fn require_reopened_history(channel: &mut PluginArtifactChannel, instance: u32, stored: &[u8], window: Option<&[u8]>, scope: &ActivationScope) -> Result<(), Fault> {
    let reopened = match window {
        Some(window) => channel.read_history_since(instance, window)?,
        None => Some(channel.read_artifact_pair_scoped(instance, scope)?.1),
    };
    if reopened.map(|reopened| history_identity(&reopened)).transpose()? == Some(history_identity(window.unwrap_or(stored))?) {
        return Ok(());
    }'''),
    ('''        channel.load_session_document(instance, artifact_id, &document.pack, &document.spr, archive.as_deref().map(Vec::as_slice), scope)?;
        channel.ensure_document_backbone(instance, scope)?;
        self.seeded''', '''        channel.load_session_document(instance, artifact_id, &document.pack, &document.spr, archive.as_deref().map(Vec::as_slice), scope)?;
        require_reopened_history(channel, instance, &document.spr, None, scope)?;
        channel.ensure_document_backbone(instance, scope)?;
        self.seeded'''),
]
check = '--check' in args
if '&document.spr, None, scope)?;' in tree(ROUTING): sys.exit(print('already applied'))
first = subprocess.run([sys.executable, os.path.join(here, '..', 'gateway-window', 'apply.py'), *args], capture_output=True, text=True)
print('gateway-window:', (first.stdout + first.stderr).strip())
if first.returncode: sys.exit(first.returncode)
if check:
    print(f'anchors of the corrections are verified when applied ({len(EDITS)} hunks)'); sys.exit()
text = tree(ROUTING)
for old, new in EDITS:
    if new in text: continue
    if text.count(old) != 1: sys.exit(f'anchor {text.count(old)} times: {old[:90]!r}')
    text = text.replace(old, new)
open(os.path.join(root, ROUTING), 'w', encoding='utf8').write(text)
laws = read(os.path.join(here, '..', 'gateway-window', 'laws.rs')) + read(os.path.join(here, 'matrix.rs'))
open(os.path.join(root, LAWS), 'w', encoding='utf8').write(laws)
open(os.path.join(root, FIXTURE), 'w', encoding='utf8').write(read(os.path.join(here, 'history-window-operations.json')))
print('corrections applied')
