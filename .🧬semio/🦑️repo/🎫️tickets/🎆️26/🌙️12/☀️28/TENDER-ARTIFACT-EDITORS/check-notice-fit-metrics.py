import json
import sqlite3
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
root = Path.cwd()
source = (root / "✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/layout_visibility.rs").read_text()
functions = source[source.index("fn glyph_width"):source.index("fn next_notice_line")]
functions += source[source.index("pub(super) fn line_count"):source.index("struct LockedFrame")]
cases = json.loads((ticket / "notice-fit-typed-cases.json").read_text())
db = sqlite3.connect(":memory:")
tests = []
for index, case in enumerate(cases):
    width, height = case["bounds"]
    x, y, iw, ih = case["inset"]
    columns, gutter = case["columns"], case["gutter"]
    column_width, capacity = db.execute(
        "select (min(?1,?3+?5)-max(0,?3)-(?7-1)*?8)/?7, "
        "max(0,cast((min(?2,?4+?6)-max(0,?4))/20 as integer))*?7",
        (width, height, x, y, iw, ih, columns, gutter),
    ).fetchone()
    text = json.dumps(case["text"], ensure_ascii=False)
    expected = "true" if case["expected"] == "fit" else "false"
    tests.append(
        f'#[test] fn case_{index}() {{ let text = {text}; let width = {float(column_width)!r}_f64; '
        f'let capacity = {capacity}_usize; let mut cursor = LayoutNoticeLineCursor::new(text); '
        f'let mut lines = 1; let mut outcome = None; for _ in 0..100_000 {{ '
        f'let mut charged = 0; let turn = cursor.advance(text, width, true, 2, |n| {{ charged += n; true }}); '
        f'assert_eq!(charged, turn.work); assert!(turn.work <= 2); '
        f'match turn.result {{ Ok(LayoutNoticeLineStep::Pending) => {{}}, '
        f'Ok(LayoutNoticeLineStep::More) => lines += 1, '
        f'Ok(LayoutNoticeLineStep::Done) => {{ outcome = Some(width > 0.0 && lines <= capacity); break; }}, '
        f'Err(LayoutNoticeLineError::TooWide) => {{ outcome = Some(false); break; }}, '
        f'Err(error) => panic!("unexpected cursor error: {{error:?}}") }} }} '
        f'assert_eq!(outcome, Some({expected})); }}'
    )
program = "mod actual {\n" + functions + "\n" + "\n".join(tests) + "\n}"
binary = ticket / "🗑️generated/notice-fit-metrics-test"
subprocess.run(["rustc", "--edition=2021", "--test", "-o", str(binary), "-"], input=program, text=True, check=True)
subprocess.run([str(binary)], check=True)
