#!/usr/bin/env python3
"""🪟️ Design B, guest side: a load window head seeds the revision chain (omitted count), a windowed store refuses every
history-moving command with history.windowed, never re-derives the history from the partial log, prints no whole document and
still answers the head of the whole log.
apply.py [--check] [--root <tree>]; needs head-v2, chain-seed and sparse-window; usable more than once."""
import pathlib, re, sys
check = '--check' in sys.argv
root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio/.cache/native-mcp/store-b')
OS = '🧰️framework/🛍️products/💻️os/🔨️modules/'
S = OS + '🏪️store/'
texts = {}
def read(path):
    if path not in texts:
        texts[path] = (root / path).read_text(encoding='utf8')
    return texts[path]
def sub(path, old, new, count=1):
    s = read(path)
    if new in s: return
    assert s.count(old) == count, (path, old[:90], s.count(old))
    texts[path] = s.replace(old, new)

H = S + '🚪️io/📝️text/📇️head/🦀️.rs'
sub(H, '''    pub before: [u8; 32],
    pub links: Vec<HistoryHeadLink>,''', '''    pub before: [u8; 32],
    /// 🕳️ How many applied edits lie before the first link.
    pub omitted: u64,
    pub links: Vec<HistoryHeadLink>,''')
sub(H, '''        state.extend_from_slice(&self.before);
        state.extend_from_slice(&(self.links.len() as u32).to_le_bytes());''', '''        state.extend_from_slice(&self.before);
        state.extend_from_slice(&self.omitted.to_le_bytes());
        state.extend_from_slice(&(self.links.len() as u32).to_le_bytes());''')
sub(H, '''        let (before, rest) = bytes.split_first_chunk::<32>()?;
        let (count, mut rest)''', '''        let (before, rest) = bytes.split_first_chunk::<32>()?;
        let (omitted, rest) = rest.split_first_chunk::<8>()?;
        let (count, mut rest)''')
sub(H, 'Some((Self { before: *before, links }, rest))', 'Some((Self { before: *before, omitted: u64::from_le_bytes(*omitted), links }, rest))')
sub(H, '/// link count (u32 LE) | (id length', '/// omitted (u64 LE) | link count (u32 LE) | (id length')
sub(H, '''    /// 📇️ How many edits are applied at this head.''', '''    /// 🪟️ Where the revision chain of a load window starts: a head that names no edit, counts applied ones as omitted and
    /// follows no log. A window carries no covered edit, so nothing of it is hydrated.
    pub fn window(&self) -> Option<([u8; 32], u64)> {
        let follows_nothing = self.through == 0 && self.position.except.is_empty() && self.position.then.is_empty();
        (follows_nothing && self.horizon.links.is_empty() && self.horizon.omitted > 0).then_some((self.horizon.before, self.horizon.omitted))
    }

    /// 📇️ How many edits are applied at this head.''')

D = S + '⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs'
sub(D, '''            before: from.checked_sub(1).and_then(|last| chain.applied.get(last)).map_or(chain.applied_seed, |record| record.prefix_digest),
''', '''            before: from.checked_sub(1).and_then(|last| chain.applied.get(last)).map_or(chain.applied_seed, |record| record.prefix_digest),
            omitted: chain.applied_omitted + from as u64,
''')
# a windowed store still answers the head of the whole log: every omitted record is an applied edit (a window has no
# exception, undone or reordered edit), and its transitions are the host's own count
sub(D, '''            || envelope.vcs.edits.len() as u64 != edits || envelope.transitions.len() as u64 != transitions''', '''            || envelope.vcs.edits.len() as u64 + self.cursor.revision_accumulator.applied_omitted != edits
            || (self.cursor.revision_accumulator.applied_omitted == 0 && envelope.transitions.len() as u64 != transitions)''')
sub(D, 'let state = semio_os_store_text_io::text_format::HistoryHeadState { through, revision: self.content_revision(),', 'let state = semio_os_store_text_io::text_format::HistoryHeadState { through: chain.applied_omitted + through, revision: self.content_revision(),')
sub(D, '''        if envelope.open_transaction.is_some() || envelope.viewer_checkpoint_id.is_some() || self.replay.pending_reprojection.is_some() || !self.live.supersessions().is_empty() {
            *kept = None;''', '''        if envelope.open_transaction.is_some() || envelope.viewer_checkpoint_id.is_some() || self.replay.pending_reprojection.is_some() || !self.live.supersessions().is_empty() || self.cursor.revision_accumulator.applied_omitted > 0 {
            *kept = None;''')

sub(D, '''        let seal = self.history_head_seal();
        let envelope = self.log.envelope();
        async move { semio_os_store_text_io::text_format::print_document_pack_sealed(''', '''        let seal = self.history_head_seal();
        let envelope = self.log.envelope();
        let windowed = self.cursor.revision_accumulator.applied_omitted > 0;
        async move {
            if windowed {
                return Err(VcsError::HistoryWindowed);
            }
            semio_os_store_text_io::text_format::print_document_pack_sealed(''')
sub(D, '''print_document_pack_sealed(envelope, seal.as_ref().map(|seal| seal.as_seal())).await }
    }''', '''print_document_pack_sealed(envelope, seal.as_ref().map(|seal| seal.as_seal())).await
        }
    }''')
sub(D, '''    /// 📸️ The whole document as its persisted `pack` + `spr` bytes''', '''    /// 🪟️ Whether this store was loaded from a window: its covered history is not here, so no whole document is printed.
    pub fn history_windowed(&self) -> bool {
        self.cursor.revision_accumulator.applied_omitted > 0
    }

    /// 📸️ The whole document as its persisted `pack` + `spr` bytes''')
APP = OS + '🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs'
sub(APP, '''            "ops" => Vec::from(store::os_store::text_format::print_document_pack(''', '''            "ops" if self.stores.store.history_windowed() => return Err(store::VcsError::HistoryWindowed.into_fault()),
            "ops" => Vec::from(store::os_store::text_format::print_document_pack(''')
Q = S + '🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs'
sub(Q, 'horizon: HistoryHeadHorizon { before: [9; 32], links }', 'horizon: HistoryHeadHorizon { before: [9; 32], omitted: 3, links }')
sub(Q, 'through: count as u64, revision: [7; 32]', 'through: count as u64 + 3, revision: [7; 32]')
sub(Q, '''        assert_eq!(HistoryHeadState::decode(&bytes[..51]), None, "a cut head is no head");''', '''        assert_eq!(HistoryHeadState::decode(&bytes[..51]), None, "a cut head is no head");
        assert_eq!(HistoryHeadState::decode(&bytes).and_then(|head| head.window()), None, "a head that follows a log is no window");''')
read(Q)
if 'fn a_window_head_names_where_its_chain_starts' not in texts[Q]:
    texts[Q] = texts[Q].rstrip('\n') + '''

/// 🪟️ A window head starts the chain after its omitted edits; a head of an empty history is no window.
#[test]
fn a_window_head_names_where_its_chain_starts() {
    use semio_os_store_text_io::text_format::{HistoryHeadHorizon, HistoryHeadState};
    for (omitted, window) in [(0, None), (1, Some(([9; 32], 1))), (300, Some(([9; 32], 300)))] {
        let head = HistoryHeadState { through: 0, revision: [7; 32], position: Default::default(), horizon: HistoryHeadHorizon { before: [9; 32], omitted, links: Vec::new() }, snapshot: vec![1] };
        assert_eq!(HistoryHeadState::decode(&head.encode()).and_then(|head| head.window()), window);
    }
}
'''

A = S + '🏗️initialization/🤝️authority/🦀️.rs'
sub(A, '''    /// already in `snapshot`. An authority that cannot start from it drops it and folds the whole history.
    fn open_from_head(&mut self, _covered: usize, _snapshot: P) {}''', '''    /// already in `snapshot`. An authority that cannot start from it drops it and folds the whole history. `window` is where
    /// the revision chain starts when the envelope holds no covered edit at all.
    fn open_from_head(&mut self, _covered: usize, _snapshot: P, _window: Option<([u8; 32], u64)>) {}''')
RP = S + '🏗️initialization/🔁️replay/🦀️.rs'
sub(RP, '''    head_snapshot: Option<Arc<P>>,
    terminal_handoff: bool,''', '''    head_snapshot: Option<Arc<P>>,
    window: Option<([u8; 32], u64)>,
    terminal_handoff: bool,''')
sub(RP, 'covered: 0,head_snapshot: None,folded: 0,', 'covered: 0,head_snapshot: None,window: None,folded: 0,')
sub(RP, '''    fn open_from_head(&mut self, covered: usize, snapshot: P) {''', '''    fn open_from_head(&mut self, covered: usize, snapshot: P, window: Option<([u8; 32], u64)>) {''')
sub(RP, '''            self.head_snapshot = Some(Arc::new(snapshot));
''', '''            self.head_snapshot = Some(Arc::new(snapshot));
            self.window = window;
''')
sub(RP, 'semio_os_spr::MutationDag::empty()));self.factory=Some(factory);', 'semio_os_spr::MutationDag::empty()));if let (Some((before,omitted)),Some(runtime))=(self.window,self.runtime.as_mut()){runtime.seed_window(before,omitted);}self.factory=Some(factory);')
RT = S + '🏗️initialization/🏃️runtime/📥️lifted/🏪️store/🦀️.rs'
s = read(RT)
if 'pub fn seed_window' not in s:
    at = s.index('    pub fn new_with_registry(')
    at = s.rfind('\n\n', 0, at) + 2
    texts[RT] = s[:at] + '''    /// 🪟️ Starts the revision chain of a load window, before any edit is taken.
    pub fn seed_window(&mut self, before: [u8; 32], omitted: u64) -> bool {
        self.revision.seed_window(before, omitted)
    }

''' + s[at:]
L = OS + '🔌️plugin/♻️lifecycle/🦀️.rs'
sub(L, '''    pub fn open_from_head(&mut self, covered: usize, snapshot: P) {''', '''    pub fn open_from_head(&mut self, covered: usize, snapshot: P, window: Option<([u8; 32], u64)>) {''')
sub(L, 'authority.open_from_head(covered, snapshot);', 'authority.open_from_head(covered, snapshot, window);')
I = OS + '🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs'
sub(I, 'job.open_from_head(state.applied_count(), snapshot);', 'job.open_from_head(state.applied_count(), snapshot, state.window());')

X = S + '⚙️engine/🎞️live/📥️lifted/🏪️store/🎞️event-sourced-history-reprojection/🦀️.rs'
sub(X, '''        self.fold_frontier = None;
        let fold = store_log.fold_live_log()?;
        let replay = self.reprojection_replay(store_log, store_cursor, &fold)?;''', '''        self.fold_frontier = None;
        // a load window holds no covered edit: only appends happen on it, so the projection already is the history's
        if store_cursor.revision_accumulator.applied_omitted > 0 {
            return Ok(Vec::new());
        }
        let fold = store_log.fold_live_log()?;
        let replay = self.reprojection_replay(store_log, store_cursor, &fold)?;''')
C = S + '⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs'
sub(C, '''        if command.moves_history() && self.local_step_pending() {''', '''        if self.cursor.revision_accumulator.applied_omitted > 0 && (command.moves_history() || matches!(command, ArtifactCommand::IngestRemote { .. })) {
            retire_command::<P, Mutation>(command);
            return Err(VcsError::HistoryWindowed);
        }
        if command.moves_history() && self.local_step_pending() {''')

V = OS + '🌿️vcs/🚨️vcs-errors/🦀️.rs'
sub(V, '''    HistoryReplaying,
''', '''    HistoryReplaying,
    /// 🪟️ The store was loaded without its covered history: the whole document has to be loaded before this step.
    HistoryWindowed,
''')
sub(V, '''            Self::HistoryReplaying => formatter.write_str("a history step still replays on this store"),''', '''            Self::HistoryReplaying => formatter.write_str("a history step still replays on this store"),
            Self::HistoryWindowed => formatter.write_str("the document was opened without its covered history"),''')
sub(V, '''            Self::HistoryReplaying => "history.replaying",''', '''            Self::HistoryReplaying => "history.replaying",
            Self::HistoryWindowed => "history.windowed",''')
CONF = OS + '🔌️plugin/👷️job/🏛️reserved/⚠️configuration/🦀️.rs'
sub(CONF, 'VcsError::HistoryReplaying=>"historyReplaying",', 'VcsError::HistoryReplaying=>"historyReplaying",VcsError::HistoryWindowed=>"historyWindowed",')
sub(CONF, '|VcsError::HistoryReplaying=>match path', '|VcsError::HistoryReplaying|VcsError::HistoryWindowed=>match path')
FAIL = S + '🕰️history/🏁️replay/⚠️failure/🦀️.rs'
sub(FAIL, 'VcsError::HistoryReplaying=>"historyReplaying",', 'VcsError::HistoryReplaying=>"historyReplaying",VcsError::HistoryWindowed=>"historyWindowed",')
sub(FAIL, '|VcsError::HistoryReplaying=>Self::Null', '|VcsError::HistoryReplaying|VcsError::HistoryWindowed=>Self::Null')
MF = OS + '🔌️plugin/🧩️composition/📬️publication/🤝️group/⚠️failure/🦀️.rs'
sub(MF, 'E::HistoryReplaying=>"historyReplaying",', 'E::HistoryReplaying=>"historyReplaying",E::HistoryWindowed=>"historyWindowed",')
sub(MF, '|E::HistoryReplaying=>Node::Null', '|E::HistoryReplaying|E::HistoryWindowed=>Node::Null')
EN = 'This document was opened without its earlier history. Load the whole document to do this.'
DE = 'Dieses Dokument wurde ohne seine frühere Historie geöffnet. Dafür das ganze Dokument laden.'
N = '🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs'
sub(N, '    ("history.replaying",', f'    ("history.windowed", "{EN}", "{DE}"),\n    ("history.replaying",')
catalog = read(N); at = catalog.index('pub const HISTORY_NOTICE_LABELS:'); end = catalog.index('\n];', at)
entries = len(re.findall(r'^    \("', catalog[at:end], re.M))
texts[N] = catalog[:at] + re.sub(r'(\[\(&str, &str, &str\); )\d+(\])', lambda m: f'{m[1]}{entries}{m[2]}', catalog[at:end], count=1) + catalog[end:]
sub('🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts', '  { code: "history.replaying",', f'  {{ code: "history.windowed", en: "{EN}", de: "{DE}" }},\n  {{ code: "history.replaying",')
sub('🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️history-notices/🔣️.json', '    {\n      "code": "history.replaying",', f'    {{\n      "code": "history.windowed",\n      "en": "{EN}",\n      "de": "{DE}"\n    }},\n    {{\n      "code": "history.replaying",')

changed = [p for p, s in texts.items() if s != (root / p).read_text(encoding='utf8')]
for p in changed:
    if not check:
        (root / p).write_text(texts[p], encoding='utf8')
print(('would write ' if check else 'wrote ') + str(len(changed)) + ' files' if changed else 'applied already')
