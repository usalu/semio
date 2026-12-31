"""🪟 Check the current pane utility methods against a SQLite lifetime model."""
import json
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
root = Path.cwd()
events = json.loads((ticket / "primary-pane-utility-trace.json").read_text())
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧰️window-actions-and-commands/🦀️.rs").read_text()

def extract(name):
    start = source.index("pub fn " + name)
    end = source.index("{", start)
    depth = 1
    while depth:
        end += 1
        depth += (source[end] == "{") - (source[end] == "}")
    return source[start:end + 1]

methods = "\n".join(extract(name) for name in ("resolve_utility_activation", "admit_window_utility", "set_active_utility", "active_utility_for_window", "utility_generation"))
steps = ",".join("(" + ",".join(json.dumps(event[key]) for key in ("op", "window", "value")) + ")" for event in events)
program = """
use std::collections::HashMap;
mod semio_renderer_wgpu_shell_chrome_state {
    pub enum ShellAnnouncement { Utility(String) }
    pub fn announce_shell(_: ShellAnnouncement) {}
}
struct ChromeState;
struct DocumentState;
impl DocumentState { fn chrome_tour_note_utility_performed(&mut self, _: &str, _: &mut ChromeState) {} }
#[derive(Default)]
struct WindowState { active_utility_by_window: HashMap<String, String>, utility_generations: HashMap<String, u64> }
impl WindowState {
""" + methods + """
}
fn main() {
    let mut state = WindowState::default();
    let (mut chrome, mut docs) = (ChromeState, DocumentState);
    for (op, window, value) in [""" + steps + """] {
        match op {
            "open" | "focus" => state.admit_window_utility(window, || Some(value.into())),
            "toggle" => {
                let next = WindowState::resolve_utility_activation(state.active_utility_for_window(window), value, false);
                state.set_active_utility(window, next, &mut chrome, &mut docs);
            }
            "retire" => { state.active_utility_by_window.remove(window); state.utility_generations.remove(window); }
            _ => unreachable!(),
        }
        println!("{}|{}|{}|{}", state.active_utility_for_window("left").unwrap_or("-"), state.utility_generation("left"), state.active_utility_for_window("right").unwrap_or("-"), state.utility_generation("right"));
    }
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory:
    binary = Path(directory) / ("pane.exe" if sys.platform == "win32" else "pane")
    rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
    subprocess.run([rustc, "--edition=2021", "-o", str(binary), "-"], input=program, text=True, check=True)
    observed = subprocess.check_output([str(binary)], text=True).splitlines()

database = sqlite3.connect(":memory:")
database.execute("CREATE TABLE panes (id TEXT PRIMARY KEY, utility TEXT, generation INTEGER NOT NULL)")
expected = []
for event in events:
    op, window, value = (event[key] for key in ("op", "window", "value"))
    if op in ("open", "focus"):
        database.execute("INSERT OR IGNORE INTO panes VALUES (?, ?, 0)", (window, value))
    elif op == "toggle":
        database.execute("UPDATE panes SET utility = CASE WHEN utility = ? THEN NULL ELSE ? END, generation = generation + 1 WHERE id = ?", (value, value, window))
    else:
        database.execute("DELETE FROM panes WHERE id = ?", (window,))
    snapshot = []
    for pane in ("left", "right"):
        row = database.execute("SELECT utility, generation FROM panes WHERE id = ?", (pane,)).fetchone()
        snapshot.extend((row[0] or "-", str(row[1])) if row else ("-", "0"))
    expected.append("|".join(snapshot))
assert observed == expected, (observed, expected)
print(f"{len(events)} pane transitions matched SQLite")
