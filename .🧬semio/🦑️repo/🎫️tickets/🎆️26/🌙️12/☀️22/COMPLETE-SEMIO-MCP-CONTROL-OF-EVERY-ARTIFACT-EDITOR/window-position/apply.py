"""🪟️ A windowed store keeps the head position it was loaded with and writes it back extended, so a history with undone or
reordered edits opens by window. Needs head-v2, chain-seed, sparse-window, window-guest, load-window. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
head = store / "🚪️io/📝️text/📇️head/🦀️.rs"
window = store / "🚪️io/📝️text/🪟️load-window/🦀️.rs"
writer = store / "⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs"
structure = store / "⚙️engine/📥️lifted/🏪️store/🗒️draft-config-store-and-checkpoint-identity/🦀️.rs"
seeded = store / "⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs"
replay = store / "🏗️initialization/🔁️replay/🦀️.rs"
texts = {}

def read(path):
    if path not in texts:
        texts[path] = path.read_text()
    return texts[path]

def replace(path, old, new, count=1):
    assert read(path).count(old) == count, (path.parent.name, old[:80], read(path).count(old))
    texts[path] = read(path).replace(old, new)

if "keep_window_position" in read(replay):
    print("applied already")
    raise SystemExit

OLD_TUPLE = "Option<([u8; 32], u64)>"
NEW_TUPLE = "Option<([u8; 32], u64, (u64, Vec<String>, Vec<String>))>"
for path in sorted(store.rglob("*.rs")):
    if "🧪️" in str(path.relative_to(store)):
        continue
    if OLD_TUPLE in path.read_text():
        texts[path] = read(path).replace(OLD_TUPLE, NEW_TUPLE)

lifecycle = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🦀️.rs"
replace(lifecycle, OLD_TUPLE, NEW_TUPLE, read(lifecycle).count(OLD_TUPLE))
replace(head, """    pub fn window(&self) -> """ + NEW_TUPLE + """ {
        let follows_nothing = self.through == 0 && self.position.except.is_empty() && self.position.then.is_empty();
        (follows_nothing && self.horizon.links.is_empty() && self.horizon.omitted > 0).then_some((self.horizon.before, self.horizon.omitted))
    }""", """    pub fn window(&self) -> """ + NEW_TUPLE + """ {
        let windowed = self.horizon.links.is_empty() && self.horizon.omitted > 0 && self.through > 0 && self.position.redo.is_empty() && self.applied_count() as u64 == self.horizon.omitted;
        windowed.then(|| (self.horizon.before, self.horizon.omitted, (self.through, self.position.except.clone(), self.position.then.clone())))
    }""")

replace(window, """    if !(state.position.except.is_empty() && state.position.then.is_empty() && state.position.redo.is_empty()) {
        return None;
    }
""", """    if !state.position.redo.is_empty() {
        return None;
    }
""")
replace(window, """    window.omitted = head.edits;
""", """    let covered = window.log.edits.iter().take(head.edits).map(|edit| edit.id.clone()).collect::<Vec<_>>();
    let applied = state.applied(window.log.edits.iter().map(|edit| edit.id.as_str()));
    let (followed, mut except, then) = HistoryHeadState::follow(covered.iter().map(String::as_str), &applied);
    except.extend(covered.iter().skip(usize::try_from(followed).ok()?).filter(|id| !then.contains(id)).cloned());
    if except.len() + then.len() > HISTORY_WINDOW_MAXIMUM_NAMED {
        return None;
    }
    (state.position.except, state.position.then) = (except, then);
    window.omitted = head.edits;
""")
replace(window, "    state.through = 0;\n", "    state.through = head.edits as u64;\n")
replace(window, "/// 🪟️ The bytes to hand a guest", """/// 🧢️ The most undone and reordered edits a window head names; a history with more is loaded whole.
const HISTORY_WINDOW_MAXIMUM_NAMED: usize = 4096;

/// 🪟️ The bytes to hand a guest""")

replace(structure, "    pub head: std::sync::Mutex<", """    /// 🪟️ For a store loaded from a window: the log records its head covers and the ones it names as unapplied and reordered.
    pub window_position: Option<(u64, Vec<String>, Vec<String>)>,
    pub head: std::sync::Mutex<""")
replace(structure, "head: Default::default()", "window_position: None, head: Default::default()")
replace(seeded, "head: Default::default()", "window_position: None, head: Default::default()")

replace(writer, "envelope.vcs.edits.len() as u64 + self.cursor.revision_accumulator.applied_omitted != edits", "envelope.vcs.edits.len() as u64 + self.window_position.as_ref().map_or(0, |window| window.0) != edits")
replace(writer, """        let (through, except, then) = semio_os_store_text_io::text_format::HistoryHeadState::follow(envelope.vcs.edits.iter().map(|edit| edit.id.as_str()), &applied);
        let position""", """        let (mut through, mut except, mut then) = semio_os_store_text_io::text_format::HistoryHeadState::follow(envelope.vcs.edits.iter().map(|edit| edit.id.as_str()), &applied);
        if let Some((covered, unapplied, reordered)) = &self.window_position {
            if reordered.is_empty() {
                through += covered;
                except = unapplied.iter().cloned().chain(except).collect();
            } else {
                (through, except, then) = (*covered, unapplied.clone(), reordered.iter().chain(applied.iter()).cloned().collect());
            }
        }
        let position""")
replace(writer, "through: chain.applied_omitted + through, revision", "through, revision")
replace(writer, "    pub fn history_windowed(&self) -> bool", """    /// 🪟️ Keeps the head position of the window this store was loaded from, to write later heads over the whole log.
    pub fn keep_window_position(&mut self, position: Option<(u64, Vec<String>, Vec<String>)>) {
        self.window_position = position;
    }

    pub fn history_windowed(&self) -> bool""")

replace(replay, "if let (Some((before,omitted)),Some(runtime))=(self.window,self.runtime.as_mut()){runtime.seed_window(before,omitted);}", "if let (Some((before,omitted,_)),Some(runtime))=(self.window.as_ref(),self.runtime.as_mut()){runtime.seed_window(*before,*omitted);}")
replace(replay, "let candidate=Box::new(ArtifactStore::from_initialized_runtime_with_owners(envelope,runtime,candidate_generation,owners));", "let mut candidate=Box::new(ArtifactStore::from_initialized_runtime_with_owners(envelope,runtime,candidate_generation,owners));candidate.keep_window_position(self.window.take().map(|window|window.2));")

if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied")
for path in sorted(texts):
    print(" ", path.relative_to(root).as_posix())
