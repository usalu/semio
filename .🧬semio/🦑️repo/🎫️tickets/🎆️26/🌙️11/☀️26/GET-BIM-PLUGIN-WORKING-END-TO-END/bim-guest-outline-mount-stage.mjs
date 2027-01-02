import { readFile, mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket = path.dirname(fileURLToPath(import.meta.url));
const parent = path.join(ticket, '🗑️generated/outline-document-authority');
const target = path.join(ticket, '🗑️generated/guest-outline-mount');
const hash = data => Bun.SHA256.hash(data, 'hex');
const receipt = await readFile(path.join(parent, 'review.json'));
if (hash(receipt) !== '99be9952d170c723b8a26b3974c426067e327a4cfa0eddd2b56f39a3b416539b') throw Error('Parent receipt changed');
const row = JSON.parse(receipt).changes.find(row => row.path.endsWith('🌳️outline-page/🦀️.rs'));
const before = await readFile(path.join(parent, row.after));
if (hash(before) !== row.after) throw Error('Parent source changed');
const seam = `#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineMountIdentity {
    pub session: String,
    pub sequence: u64,
    pub window_id: String,
    pub kind: String,
    pub incarnation: String,
    pub revision: u64,
}

/// 🪪 Captures only the immutable paint identity explicitly supplied by the lifecycle.
pub fn capture_outline_mount(painted: Option<&OutlineMountIdentity>, committed: Option<&OutlineMountIdentity>) -> Option<OutlineMountIdentity> {
    let (painted, committed) = (painted?, committed?);
    if painted.session.is_empty() || painted.sequence == 0 || painted.window_id.is_empty() || painted.kind.is_empty() || painted.incarnation.is_empty() || painted.revision == 0 || painted != committed { return None; }
    Some(painted.clone())
}

/// 🛡️ Requires the captured identity to remain the exact committed pane before beginning work.
pub fn begin_outline_mount(captured: &OutlineMountIdentity, committed: Option<&OutlineMountIdentity>, window_id: &str, kind: &str) -> bool {
    captured.window_id == window_id && captured.kind == kind && committed == Some(captured)
}

`;
const source = before.toString();
const anchor = '    let mut next = ctx.window_transient.clone();';
if (source.split(anchor).length !== 2) throw Error('Page preimage changed');
const guard = `    let lifecycle_painted: Option<&OutlineMountIdentity> = None;
    let lifecycle_committed: Option<&OutlineMountIdentity> = None;
    let captured = capture_outline_mount(lifecycle_painted, lifecycle_committed).ok_or_else(stale)?;
    if !begin_outline_mount(&captured, lifecycle_committed, window.window_id(), window.window_kind_id()) { return Err(stale()); }
`;
const result = source.replace('pub fn handle(', seam + 'pub fn handle(').replace(anchor, guard + anchor);
const after = hash(result);
await mkdir(target, {recursive:true});
await writeFile(path.join(target, after), result);
await writeFile(path.join(target, 'review.json'), JSON.stringify({schema:'semio.bim.source-layer-review/v1',changes:[{path:row.path,before:row.after,after,source:'object',stage:row.stage}]},null,2)+'\n');
console.log(JSON.stringify({before:row.after,after}));
