"""🔢️ `ArtifactStore::history_facts()` (edit records plus transitions of the whole document) and `history_omitted()`; the load window
head also carries how many transitions it leaves out. Needs window-position. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
head = store / "🚪️io/📝️text/📇️head/🦀️.rs"
window = store / "🚪️io/📝️text/🪟️load-window/🦀️.rs"
writer = store / "⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs"
suite = store / "🧪️tests/🧪️supersede-replay"
library = suite / "🦀️.rs"
texts = {}

def read(path):
    if path not in texts:
        texts[path] = path.read_text()
    return texts[path]

def replace(path, old, new, count=1):
    assert read(path).count(old) == count, (path.parent.name, old[:80], read(path).count(old))
    texts[path] = read(path).replace(old, new)

if "history_facts" in read(writer):
    print("applied already")
    raise SystemExit

OLD = "(u64, Vec<String>, Vec<String>)"
NEW = "(u64, Vec<String>, Vec<String>, u64)"
for path in [*sorted(store.rglob("*.rs")), root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🦀️.rs"]:
    if OLD in path.read_text():
        texts[path] = read(path).replace(OLD, NEW)

texts[head] = read(head).replace("applied: &[String]) -> " + NEW + " {", "applied: &[String]) -> " + OLD + " {")
replace(head, "    pub omitted: u64,\n", "    pub omitted: u64,\n    /// 🕳️ How many transitions a load window leaves out; zero in a head of a whole log.\n    pub omitted_transitions: u64,\n")
replace(head, "        state.extend_from_slice(&self.omitted.to_le_bytes());\n", "        state.extend_from_slice(&self.omitted.to_le_bytes());\n        state.extend_from_slice(&self.omitted_transitions.to_le_bytes());\n")
replace(head, "        let (omitted, rest) = rest.split_first_chunk::<8>()?;\n", "        let (omitted, rest) = rest.split_first_chunk::<8>()?;\n        let (omitted_transitions, rest) = rest.split_first_chunk::<8>()?;\n")
replace(head, "omitted: u64::from_le_bytes(*omitted), links }", "omitted: u64::from_le_bytes(*omitted), omitted_transitions: u64::from_le_bytes(*omitted_transitions), links }")
replace(head, "/// omitted (u64 LE) | link count", "/// omitted (u64 LE) | omitted transitions (u64 LE) | link count")
replace(head, "self.position.except.clone(), self.position.then.clone())))", "self.position.except.clone(), self.position.then.clone(), self.horizon.omitted_transitions)))")

replace(window, "state.horizon = HistoryHeadHorizon { before", "state.horizon = HistoryHeadHorizon { omitted_transitions: window.omitted_transitions as u64, before")

replace(writer, "            omitted: chain.applied_omitted", "            omitted_transitions: 0,\n            omitted: chain.applied_omitted")
replace(writer, "if let Some((covered, unapplied, reordered)) = &self.window_position {", "if let Some((covered, unapplied, reordered, _)) = &self.window_position {")
replace(writer, "|| (self.cursor.revision_accumulator.applied_omitted == 0 && envelope.transitions.len() as u64 != transitions)", "|| envelope.transitions.len() as u64 + self.window_position.as_ref().map_or(0, |window| window.3) != transitions")
replace(writer, "    pub fn history_windowed(&self) -> bool", """    /// 🕳️ The edit records and transitions of the document that this store does not hold: what its load window left out.
    pub fn history_omitted(&self) -> (u64, u64) {
        self.window_position.as_ref().map_or((0, 0), |window| (window.0, window.3))
    }

    /// 🔢️ The committed edit records plus history transitions of the whole document, in constant time: it grows with every edit,
    /// undo, redo and other recorded history move, and a reopened or windowed store answers what the whole one does. An edit
    /// amended in place and an open transaction record nothing.
    pub fn history_facts(&self) -> u64 {
        let envelope = self.log.envelope();
        let (edits, transitions) = self.history_omitted();
        envelope.vcs.edits.len() as u64 + edits + envelope.transitions.len() as u64 + transitions
    }

    pub fn history_windowed(&self) -> bool""")

laws = suite / "📇️head-alternative-facts"
jobs_law = suite / "🪟️window-load/🦀️.rs"
replace(jobs_law, "    async fn opened_window(", "    pub(super) async fn opened_window(")
include = 'include!("📇️history-head/🦀️.rs");'
replace(library, include, include + '\ninclude!("🔢️history-facts/🦀️.rs");')
for path in [suite / "📇️history-head/🦀️.rs", jobs_law]:
    texts[path] = read(path).replace("omitted: 3, links", "omitted: 3, omitted_transitions: 0, links").replace("omitted, links: Vec::new()", "omitted, omitted_transitions: 0, links: Vec::new()")

law = suite / "📇️history-head/🦀️.rs"
start = read(law).index("/// 🪟️ A window head starts the chain after its omitted edits")
assert read(law)[start:].count("#[test]") == 1, "the window law is no longer the last one"
texts[law] = read(law)[:start] + (pathlib.Path(__file__).parent / "window-head-law.rs").read_text()

if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
(suite / "🔢️history-facts").mkdir(exist_ok=True)
(suite / "🔢️history-facts/🦀️.rs").write_text((pathlib.Path(__file__).parent / "law.rs").read_text())
for path, text in texts.items():
    path.write_text(text)
print("applied")
