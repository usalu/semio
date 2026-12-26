"""🚩️ A load window head says so (`omitted_transitions` is `Some`): a head that follows its whole log can otherwise name the same
position, and was taken for a window. Its log holds none of the covered edits, so it applies none of them to that log.
Run after history-facts. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
head = store / "🚪️io/📝️text/📇️head/🦀️.rs"
window = store / "🚪️io/📝️text/🪟️load-window/🦀️.rs"
writer = store / "⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs"
suite = store / "🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs"
texts = {}

def read(path):
    if path not in texts:
        texts[path] = path.read_text()
    return texts[path]

def replace(path, old, new, count=1):
    assert read(path).count(old) == count, (path.parent.name, old[:80], read(path).count(old))
    texts[path] = read(path).replace(old, new)

if "omitted_transitions: Option<u64>" in read(head):
    print("applied already")
    raise SystemExit

replace(head, "pub const HISTORY_FOLD_VERSION: u32 = 2;", "pub const HISTORY_FOLD_VERSION: u32 = 3;")
replace(head, "    /// 🕳️ How many transitions a load window leaves out; zero in a head of a whole log.\n    pub omitted_transitions: u64,\n", "    /// 🚩️ `Some` marks the head of a load window and counts the transitions it leaves out; `None` follows its whole log.\n    pub omitted_transitions: Option<u64>,\n")
replace(head, "        state.extend_from_slice(&self.omitted_transitions.to_le_bytes());\n", "        state.push(u8::from(self.omitted_transitions.is_some()));\n        state.extend_from_slice(&self.omitted_transitions.unwrap_or_default().to_le_bytes());\n")
replace(head, "        let (omitted_transitions, rest) = rest.split_first_chunk::<8>()?;\n", "        let (&window, rest) = rest.split_first().filter(|(flag, _)| **flag < 2)?;\n        let (omitted_transitions, rest) = rest.split_first_chunk::<8>()?;\n")
replace(head, "omitted_transitions: u64::from_le_bytes(*omitted_transitions), links }", "omitted_transitions: (window == 1).then(|| u64::from_le_bytes(*omitted_transitions)), links }")
replace(head, "| omitted transitions (u64 LE) |", "| window flag (u8) | omitted transitions (u64 LE) |")
replace(head, "    /// 📇️ The applied edits of a log in `log` order.\n", "    /// 📇️ The applied edits of a log in `log` order; none in the log of a load window, which holds only later edits.\n")
replace(head, "        let except = self.position.except.iter().map(String::as_str).collect::<HashSet<_>>();\n", "        if self.horizon.omitted_transitions.is_some() {\n            return Vec::new();\n        }\n        let except = self.position.except.iter().map(String::as_str).collect::<HashSet<_>>();\n")
replace(head, "        let windowed = self.horizon.links.is_empty()", "        let transitions = self.horizon.omitted_transitions?;\n        let windowed = self.horizon.links.is_empty()")
replace(head, "self.position.then.clone(), self.horizon.omitted_transitions)))", "self.position.then.clone(), transitions)))")
replace(store / "🚪️io/📝️text/🦀️.rs", "pub use head::{adopt_history_head, ", "pub use head::{adopt_history_head, HISTORY_FOLD_VERSION, ")
replace(window, "omitted_transitions: window.omitted_transitions as u64, before", "omitted_transitions: Some(window.omitted_transitions as u64), before")
replace(writer, "omitted_transitions: 0,\n", "omitted_transitions: None,\n")
replace(suite, "omitted: 3, omitted_transitions: 0, links", "omitted: 3, omitted_transitions: None, links")
initializer = store / "🏗️initialization/🔁️replay/🦀️.rs"
replace(initializer, "            self.covered = covered;\n", "            self.covered = if window.is_some() { 0 } else { covered };\n")
replace(head, '/// 📇️ A position, how far it follows log order, the content revision it had and the snapshot pack its replay builds, as\n/// the `state` of a history head record:\n', "/// 📇️ The `state` of a history head record. Invariant: the pack beside the log is the genesis pack; `snapshot` is the state after the\n/// first `edits` records of the log the head is sealed in (applied as `through`, `except` and `then` say), and only the records\n/// after them are replayed on it; a load window's head is sealed with `edits` 0, its log holds only those later records, its\n/// `through`, `except` and `then` name the records of the whole log left out, and nothing of its own log counts as covered.\n///\n/// Layout: a position, how far it follows log order, the content revision it had and that snapshot:\n")
start = read(suite).index("/// 🪟️ A window head starts the chain after its omitted edits")
assert read(suite)[start:].count("#[test]") == 1, "the window law is no longer the last one"
texts[suite] = read(suite)[:start] + (pathlib.Path(__file__).parent / "window-head-law.rs").read_text()

if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied")
