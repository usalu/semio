"""🧭 Check the native keyboard decision against the shared browser cases."""
import json, os, subprocess, tempfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
fixture = json.loads(Path("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/confirmation.json").read_text(encoding="utf-8"))
module = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎹️commands/🧰️window-actions-and-commands/navigation.rs").resolve()
def quote(text):
    return json.dumps(text, ensure_ascii=False)

keys = Path("🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🤝️window-engagement/⌨️keys/🦀️.rs").resolve()
source = """
extern crate self as semio_ui_declaration;
pub mod layout {
    #[path = """ + quote(str(keys)) + """]
    pub mod engagement_keys;
    #[derive(Debug, Clone)]
    pub struct Action { pub controller_id: String, pub action: String }
    #[derive(Debug, Clone)]
    pub struct WindowEngagementPossible {
        pub action: Option<Action>,
        pub id: String, pub label: String, pub detail: Option<String>, pub shortcut: Option<String>
    }
}
use layout::WindowEngagementPossible as Row;
""" + '#[path = ' + quote(str(module)) + '] mod navigation;\nfn main() {\n'
source += "let options: Vec<Row> = vec!["
for row in fixture["rows"]:
    action = 'Some(layout::Action { controller_id: "framework".into(), action: ' + quote(row["verb"]) + '.into() })' if "verb" in row else 'None'
    source += 'Row { id: ' + quote(row["id"]) + '.into(), label: ' + quote(row["label"]) + '.into(), detail: None, shortcut: None, action: ' + action + ' },'
source += '];'
for index, expected in enumerate(fixture["labels"]):
    source += f'assert_eq!(navigation::search_row_label(&options[{index}]), {quote(expected)});'
for case in fixture["filters"]:
    source += 'let found: Vec<_> = navigation::filter_search_possibles(' + quote(case["draft"]) + ', &options).iter().map(|row| row.id.as_str()).collect();'
    source += 'let expected: Vec<&str> = vec!' + quote([fixture["rows"][i]["id"] for i in case["order"]]) + '; assert_eq!(found, expected);'
for case in fixture["cases"]:
    source += 'let rows: Vec<Row> = vec!['
    for i in case["order"]:
        source += f'options[{i}].clone(),'
    source += ']; let draft = ' + quote(case["draft"]) + ';'
    if "choice" in case:
        source += 'let chosen = navigation::SearchChoice::new(' + quote(case["query"]) + ', ' + quote(case["choice"]) + ').index(draft, rows.iter());'
    else:
        source += 'let chosen: Option<usize> = None;'
    source += 'assert_eq!(chosen.unwrap_or(0), ' + str(case["active"]) + ');'
    for key in ["enter", "space"]:
        expected = 'Some(' + quote(case[key]) + ')' if case[key] else 'None'
        closed = json.dumps(key == "space" and not case.get("open", False))
        source += 'assert_eq!(navigation::search_confirmed_index(draft, &rows, chosen, ' + closed + ').map(|i| rows[i].id.as_str()), ' + expected + ');'
source += 'println!("Passed native navigation decisions"); }'
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(dir=generated) as out:
        binary = Path(out) / ("search.exe" if os.name == "nt" else "navigation")
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-o", str(binary), "-"], input=source.encode(), check=True)
        subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", "-c", "import subprocess,sys;subprocess.run([sys.argv[1]],check=True)", str(binary.resolve())], check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
