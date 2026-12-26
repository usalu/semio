"""🕰️ A head of another fold version is read by no open, yet counted as current until later edits or a history move outweighed it:
such a document stayed on full replay. It is now due at the next save. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
modules = root / "🧰️framework/🛍️products/💻️os/🔨️modules"
store = modules / "🏪️store"
head = store / "🚪️io/📝️text/📇️head/🦀️.rs"
sync = store / "🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs"
gateway = modules / "🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs"
suite = store / "🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs"
texts = {}

def read(path):
    if path not in texts:
        texts[path] = path.read_text()
    return texts[path]

def replace(path, old, new):
    assert read(path).count(old) == 1, (path.parent.name, old[:80], read(path).count(old))
    texts[path] = read(path).replace(old, new)

if "pub async fn history_head_due" in read(head):
    print("applied already")
    raise SystemExit

anchor = "pub async fn current_history_head(spr: &[u8])"
start = read(head).rfind("\n\n", 0, read(head).index(anchor)) + 2
texts[head] = read(head)[:start] + '''/// 📇️ The counts a new head is due for: [`semio_os_spr::history_head_due`]'s, and also those of a log whose current head is of
/// another fold version or shape, which no open reads.
pub async fn history_head_due(spr: &[u8]) -> Result<Option<(u64, u64)>, semio_os_spr::ProtocolError> {
    if let Some(due) = semio_os_spr::history_head_due(spr).await? {
        return Ok(Some(due));
    }
    Ok(match semio_os_spr::history_head(spr).await? {
        semio_os_spr::HistoryHead::Current { state, edits, transitions, later_edits, later_transitions } if HistoryHeadState::decode(&state).is_none() => Some(((edits + later_edits) as u64, (transitions + later_transitions) as u64)),
        _ => None,
    })
}

''' + read(head)[start:]
replace(store / "🚪️io/📝️text/🦀️.rs", "pub use head::{adopt_history_head, ", "pub use head::{adopt_history_head, history_head_due, ")
replace(sync, "semio_os_spr::history_head_due(&stored)", "semio_os_store_text_io::text_format::history_head_due(&stored)")
replace(gateway, "store::os_spr::history_head_due(spr)", "store::os_store::text_format::history_head_due(spr)")
texts[suite] = read(suite).rstrip("\n") + "\n\n" + (pathlib.Path(__file__).parent / "law.rs").read_text()
law = "/// 🪟️ A window head starts the chain after its omitted edits"
if law in texts[suite]:
    start = texts[suite].index(law)
    end = texts[suite].index("/// 🕰️ A pair whose head is of an earlier fold version")
    window, due = texts[suite][start:end], texts[suite][end:]
    texts[suite] = texts[suite][:start] + due + "\n" + window.rstrip("\n") + "\n"

if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied")
