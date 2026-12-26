"""📇️ Head state v2: a head also carries the revision chain before its horizon and the chain links of the last applied edits.
`--check` verifies the anchors; `--root <tree>` applies to another source tree."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
head = store / "🚪️io/📝️text/📇️head/🦀️.rs"
text_io = store / "🚪️io/📝️text/🦀️.rs"
writer = store / "⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs"
laws = store / "🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs"
texts = {path: path.read_text() for path in (head, text_io, writer, laws)}
if "HistoryHeadHorizon" in texts[head]:
    print("applied already")
    raise SystemExit

def replace(path, old, new, count=1):
    assert texts[path].count(old) == count, (path.parent.name, old[:70], texts[path].count(old))
    texts[path] = texts[path].replace(old, new)

replace(head, "pub const HISTORY_FOLD_VERSION: u32 = 1;\n", """pub const HISTORY_FOLD_VERSION: u32 = 2;

/// 🪟️ The last applied edits a head names one by one with their revision chain: undo inside this horizon needs nothing before it.
pub const HISTORY_HEAD_HORIZON: usize = 16;

/// 🔗️ One applied edit of the horizon: its id, its own digest and the revision chain up to and including it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryHeadLink {
    pub id: String,
    pub edit_digest: [u8; 32],
    pub prefix_digest: [u8; 32],
}

/// 🪟️ The revision chain a head carries: the digest before the first link, then one link per edit of the horizon.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryHeadHorizon {
    pub before: [u8; 32],
    pub links: Vec<HistoryHeadLink>,
}

impl HistoryHeadHorizon {
    fn write(&self, state: &mut Vec<u8>) {
        state.extend_from_slice(&self.before);
        state.extend_from_slice(&(self.links.len() as u32).to_le_bytes());
        for link in &self.links {
            state.extend_from_slice(&(link.id.len() as u32).to_le_bytes());
            state.extend_from_slice(link.id.as_bytes());
            state.extend_from_slice(&link.edit_digest);
            state.extend_from_slice(&link.prefix_digest);
        }
    }

    fn read(bytes: &[u8]) -> Option<(Self, &[u8])> {
        let (before, rest) = bytes.split_first_chunk::<32>()?;
        let (count, mut rest) = rest.split_first_chunk::<4>()?;
        let count = usize::try_from(u32::from_le_bytes(*count)).ok().filter(|count| *count <= HISTORY_HEAD_HORIZON)?;
        let mut links = Vec::with_capacity(count);
        for _ in 0..count {
            let (length, after) = rest.split_first_chunk::<4>()?;
            let (id, after) = after.split_at_checked(usize::try_from(u32::from_le_bytes(*length)).ok()?)?;
            let (edit_digest, after) = after.split_first_chunk::<32>()?;
            let (prefix_digest, after) = after.split_first_chunk::<32>()?;
            links.push(HistoryHeadLink { id: std::str::from_utf8(id).ok()?.to_string(), edit_digest: *edit_digest, prefix_digest: *prefix_digest });
            rest = after;
        }
        Some((Self { before: *before, links }, rest))
    }
}
""")
replace(head, """/// `fold version (u32 LE) | through (u64 LE) | revision [32] | position length (u64 LE) | position JSON | snapshot pack`.""",
        """/// `fold version (u32 LE) | through (u64 LE) | revision [32] | position length (u64 LE) | position JSON | chain before [32] |
/// link count (u32 LE) | (id length (u32 LE) | id | edit digest [32] | prefix digest [32])* | snapshot pack`.""")
replace(head, "    pub position: HistoryHeadPosition,\n    pub snapshot: Vec<u8>,\n}", "    pub position: HistoryHeadPosition,\n    pub horizon: HistoryHeadHorizon,\n    pub snapshot: Vec<u8>,\n}")
replace(head, "        state.extend_from_slice(position.as_bytes());\n", "        state.extend_from_slice(position.as_bytes());\n        self.horizon.write(&mut state);\n")
replace(head, """        let (position, snapshot) = rest.split_at_checked(usize::try_from(u64::from_le_bytes(*length)).ok()?)?;""",
        """        let (position, rest) = rest.split_at_checked(usize::try_from(u64::from_le_bytes(*length)).ok()?)?;
        let (horizon, snapshot) = HistoryHeadHorizon::read(rest)?;""")
replace(head, "revision: *revision, position, snapshot: snapshot.to_vec() })", "revision: *revision, position, horizon, snapshot: snapshot.to_vec() })")
replace(text_io, "HistoryHeadPosition, HistoryHeadSeal", "HistoryHeadHorizon, HistoryHeadLink, HISTORY_HEAD_HORIZON, HistoryHeadPosition, HistoryHeadSeal")
replace(writer, """        let redo_is_empty = position.redo.is_empty();
""", """        let chain = &self.cursor.revision_accumulator;
        let from = chain.applied.len().saturating_sub(semio_os_store_text_io::text_format::HISTORY_HEAD_HORIZON);
        let horizon = semio_os_store_text_io::text_format::HistoryHeadHorizon {
            before: from.checked_sub(1).and_then(|last| chain.applied.get(last)).map_or(chain.identity_digest, |record| record.prefix_digest),
            links: chain.applied.iter_from(from).zip(applied.iter().skip(from)).map(|(record, id)| semio_os_store_text_io::text_format::HistoryHeadLink { id: id.clone(), edit_digest: record.edit_digest, prefix_digest: record.prefix_digest }).collect(),
        };
        let redo_is_empty = position.redo.is_empty();
""")
replace(writer, "revision: self.content_revision(), position, snapshot }.encode();", "revision: self.content_revision(), position, horizon, snapshot }.encode();")
replace(laws, "snapshot: Vec::new() };", "horizon: Default::default(), snapshot: Vec::new() };", texts[laws].count("snapshot: Vec::new() };"))
texts[laws] += """
/// 🪟️ A head carries the chain of at most the last applied edits, and reads back exactly what it wrote.
#[test]
fn a_head_carries_the_chain_of_its_horizon() {
    use semio_os_store_text_io::text_format::{HISTORY_HEAD_HORIZON, HistoryHeadHorizon, HistoryHeadLink, HistoryHeadState};
    for count in [0, 1, HISTORY_HEAD_HORIZON] {
        let links = (0..count).map(|index| HistoryHeadLink { id: format!("edit-{index}"), edit_digest: [index as u8; 32], prefix_digest: [index as u8 + 1; 32] }).collect();
        let head = HistoryHeadState { through: count as u64, revision: [7; 32], position: Default::default(), horizon: HistoryHeadHorizon { before: [9; 32], links }, snapshot: vec![1, 2, 3] };
        let bytes = head.encode();
        assert_eq!(HistoryHeadState::decode(&bytes), Some(head));
        assert_eq!(HistoryHeadState::decode(&bytes[..51]), None, "a cut head is no head");
    }
}
"""
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied")
