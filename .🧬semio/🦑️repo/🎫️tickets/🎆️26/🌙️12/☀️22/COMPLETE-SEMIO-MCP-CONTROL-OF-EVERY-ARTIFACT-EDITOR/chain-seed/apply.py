"""🔗️ A revision chain that starts partway through a history: `applied_seed` and `applied_omitted` of the cursor revision
accumulator, carried by every place that builds one. Needs `head-v2`. `--check`, `--root <tree>`."""
import pathlib, re, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
ledger = store / "📒️ledger/🦀️.rs"
texts = {ledger: ledger.read_text()}
if "applied_omitted" in texts[ledger]:
    print("applied already")
    raise SystemExit

def replace(path, old, new, count=1):
    text = texts.setdefault(path, path.read_text())
    assert text.count(old) == count, (path.relative_to(store).as_posix(), old[:70], text.count(old))
    texts[path] = text.replace(old, new)

replace(ledger, "    pub identity_digest: [u8; 32],\n    pub applied: semio_os_vcs::HistoryPageStack<CursorRevisionRecord>,", """    pub identity_digest: [u8; 32],
    pub applied_seed: [u8; 32],
    pub applied_omitted: u64,
    pub applied: semio_os_vcs::HistoryPageStack<CursorRevisionRecord>,""")
replace(ledger, "Self { identity_digest, applied: semio_os_vcs::HistoryPageStack::new(),", "Self { identity_digest, applied_seed: identity_digest, applied_omitted: 0, applied: semio_os_vcs::HistoryPageStack::new(),")
replace(ledger, """b"applied", self.identity_digest, &mut self.applied_tail_chains""", """b"applied", self.applied_seed, &mut self.applied_tail_chains""")
replace(ledger, """        let applied = self.applied.last().map_or(self.identity_digest, |record| record.prefix_digest);""", """        let applied = self.applied.last().map_or(self.applied_seed, |record| record.prefix_digest);""")
replace(ledger, "&(self.applied.len() as u64).to_be_bytes()", "&(self.applied_omitted + self.applied.len() as u64).to_be_bytes()")
replace(ledger, """    pub fn index_applied_edit<""", """    /// 🪟️ Starts the applied chain after `omitted` edits whose chain ends in `before`; only for an accumulator that holds none yet.
    pub fn seed_window(&mut self, before: [u8; 32], omitted: u64) -> bool {
        if !self.applied.is_empty() {
            return false;
        }
        (self.applied_seed, self.applied_omitted) = (before, omitted);
        true
    }

    pub fn index_applied_edit<""")
replace(store / "📒️ledger/📥️lifted/♻️retirement/🦀️.rs", "{ identity_digest, applied, redo,", "{ identity_digest, applied_seed, applied_omitted, applied, redo,")

copied = store / "⚙️engine/🧳️bundle/📚️metadata/🦀️.rs"
replace(copied, "identity_digest:store.cursor.revision_accumulator.identity_digest,", "identity_digest:store.cursor.revision_accumulator.identity_digest,applied_seed:store.cursor.revision_accumulator.applied_seed,applied_omitted:store.cursor.revision_accumulator.applied_omitted,")
literal = re.compile(r"CursorRevisionAccumulator\s*\{\s*identity_digest\s*(:\s*(\[0;\s*32\]))?\s*,(?!\s*applied_seed)")
for path in sorted(store.rglob("*.rs")):
    text = texts.get(path, path.read_text())
    if path == ledger or not literal.search(text):
        continue
    def fill(match):
        value = match.group(2) or "identity_digest"
        return match.group(0) + f"applied_seed:{value},applied_omitted:0,"
    texts[path] = literal.sub(fill, text)

copies = re.compile(r"(?<![\w.])identity_digest\s*:\s*((?:store|store_cursor)(?:\.cursor)?\.revision_accumulator)\.identity_digest,(?!\s*applied_seed)")
for name in ("⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs", "⚙️engine/🧳️bundle/🦀️.rs", "⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs"):
    path = store / name
    text = texts.get(path, path.read_text())
    text, found = copies.subn(lambda match: f"{match.group(0)}applied_seed:{match.group(1)}.applied_seed,applied_omitted:{match.group(1)}.applied_omitted,", text)
    assert found, name
    texts[path] = text
writer = store / "⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs"
replace(writer, ".map_or(chain.identity_digest, |record| record.prefix_digest)", ".map_or(chain.applied_seed, |record| record.prefix_digest)")
texts[ledger] += """
#[cfg(test)]
mod revision_window_tests {
    use super::*;

    /// 🪟️ An accumulator seeded partway through answers the revision the whole one answers.
    #[test]
    fn a_seeded_window_answers_the_revision_of_the_whole_chain() {
        let identity = [3; 32];
        let accumulator = || CursorRevisionAccumulator { identity_digest: identity, applied_seed: identity, applied_omitted: 0, applied: semio_os_vcs::HistoryPageStack::new(), redo: semio_os_vcs::HistoryPageStack::new(), applied_tail_chains: None, mutation_positions: protocol::HistoryFoldIndex::new(), indexed_edits: protocol::HistoryFoldIndex::new(), unit_flags: protocol::HistoryFoldIndex::new() };
        let records = (0..40u8).scan(identity, |previous, index| {
            *previous = CursorRevisionAccumulator::hash_record(b"applied", &[previous, &[index; 32]]);
            Some(CursorRevisionRecord::new(None, [index; 32], [index; 32], *previous))
        }).collect::<Vec<_>>();
        let (mut whole, mut window) = (accumulator(), accumulator());
        records.iter().for_each(|record| whole.applied.push(record.clone()));
        assert!(window.seed_window(records[23].prefix_digest, 24));
        assert!(!whole.seed_window([0; 32], 1), "a chain that already runs is not moved");
        records[24..].iter().for_each(|record| window.applied.push(record.clone()));
        assert_eq!(window.revision(Some("checkpoint")), whole.revision(Some("checkpoint")));
    }
}
"""
if "--check" in sys.argv:
    print("anchors hold")
else:
    for path, text in texts.items():
        path.write_text(text)
    print("applied")
for path in texts:
    print(" ", path.relative_to(store).as_posix())
