"""🔗 Exercise the exact selection recoveries from live and retained Rust without the terminal."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

terminal = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal")
path = terminal / "📋️panes/🦀️.rs"
source = path.read_text()
baseline = (Path(sys.argv[1]) / path).read_text()
fixture = terminal / "🧪️tests/🔬️unit/🔗️open-ready/ready-selection.json"
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)

begin = source.index("    fn restore_selection(")
selection = source[begin:source.index("\n    }", begin) + len("\n    }")]
begin = baseline.index("            let restored = keep.as_ref().filter(")
old_selection = baseline[begin:baseline.index("\n            let fleet", begin)]
cases = json.loads(fixture.read_text())["cases"]

def action(row):
    variant = {"open_ready": "OpenReady", "session": "Session"}[row[0]]
    return f"RowAction::{variant}({json.dumps(row[1])}.into())"

def vector(case):
    rows = ", ".join(f"(String::new(), {action(row)})" for row in case["rows"])
    wanted = f"Some({action(case['expected'])})" if case["expected"] else "None"
    return f"({json.dumps(case['name'])}, {action(case['selected'])}, vec![{rows}], {wanted})"

head = """
#[derive(PartialEq, Eq, Debug)]
enum RowAction { None, Session(String), OpenReady(String) }
struct Pane { rows: Vec<(String, RowAction)> }
struct Window { pane: Pane }
"""
law = f"""
impl Pane {{
    {selection}
}}
fn old_selection(window: &Window, keep: Option<RowAction>) -> Option<usize> {{
    {old_selection}
    restored
}}

#[test]
fn ready_child_recovers_its_own_session_while_exact_actions_stay_selected() {{
    let cases = [{",".join(vector(case) for case in cases)}];
    for (name, selected, rows, expected) in cases {{
        let window = Window {{ pane: Pane {{ rows }} }};
        let chosen = window.pane.restore_selection(Some(&selected)).map(|at| &window.pane.rows[at].1);
        assert_eq!(chosen, expected.as_ref(), "{{name}}");
        if name.starts_with("ready row removed") {{
            assert_eq!(old_selection(&window, Some(selected)), None, "{{name}} did not originally hold its identity");
        }}
    }}
}}
"""

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="ready-selection-", dir=generated) as work:
        scratch = Path(work).resolve()
        src = scratch / "unit.rs"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        src.write_text(head + law, encoding="utf-8")
        env = {**os.environ, "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        subprocess.run([compiler, "--test", "--edition=2021", str(src), "-o", str(exe)], check=True, env=env)
        raise SystemExit(subprocess.run([exe, "--nocapture"], check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
