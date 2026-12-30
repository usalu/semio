from pathlib import Path
import csv
import io
import json
import subprocess

root = Path.cwd()
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard"
fixture = json.loads((base / "🧪️tests/🧫️fixtures/tab-separated.json").read_text())
rust = lambda value: json.dumps(value, ensure_ascii=False)
checks = []
for case in fixture["cases"]:
    if "error" in case:
        try:
            list(csv.reader(io.StringIO(case["text"], newline=""), delimiter="\t", strict=True))
        except csv.Error:
            pass
        else:
            raise AssertionError((case["name"], "third-party CSV accepted malformed input"))
        checks.append("assert_eq!(tab_separated::collect(" + rust(case["text"]) + ").unwrap_err(), " + rust(case["error"]) + ");")
    else:
        actual = [row if row else [""] for row in csv.reader(io.StringIO(case["text"], newline=""), delimiter="\t", strict=False)]
        assert actual == case["rows"], (case["name"], actual, case["rows"])
        rows = ["vec![" + ",".join("String::from(" + rust(cell) + ")" for cell in row) + "]" for row in case["rows"]]
        expected = "vec![" + ",".join(rows) + "]" if rows else "Vec::<Vec<String>>::new()"
        checks.append("assert_eq!(tab_separated::collect(" + rust(case["text"]) + ").unwrap(), " + expected + "); ")
limits = fixture["limits"]
checks.append("let max = vec![" + rust(limits["field"]) + "; " + str(limits["cells"]) + "].join(" + rust(limits["delimiter"]) + "); assert_eq!(tab_separated::collect(&max).unwrap()[0].len(), " + str(limits["cells"]) + ");")
checks.append("let over = vec![" + rust(limits["field"]) + "; " + str(limits["cells"] + 1) + "].join(" + rust(limits["delimiter"]) + "); assert!(tab_separated::collect(&over).is_err());")
checks.append('let original = String::from("é\\tx"); let alternate = original.clone(); let mut cursor = tab_separated::TabSeparatedActions::new(&original); assert!(cursor.matches_source(&original)); assert!(!cursor.matches_source(&alternate)); assert!(cursor.next(&original,0).unwrap().is_none()); assert_eq!(cursor.position(),0);')
held = Path("/Users/ueli/.l/3f08/c/098a7aa8b7ac") / base.relative_to(root) / "🦀️.rs"
old = held.read_text()
start = old.index("pub fn parse_tab_separated(")
end = old.index("fn project_clipboard_selection", start)
old = old[start:end].replace("pub fn parse_tab_separated(", "fn held_parse_tab_separated(", 1)
exhaustive = r'''fn compare(text: &mut String, remaining: usize) {
    assert_eq!(tab_separated::collect(text), held_parse_tab_separated(text), "input: {:?}", text);
    if remaining == 0 { return; }
    for character in ['a', '"', '\t', '\r', '\n', 'é'] {
        let length = text.len(); text.push(character); compare(text, remaining - 1); text.truncate(length);
    }
}
'''
source = "const MAX_CELLS: usize = " + str(limits["cells"]) + ";\n#[path = " + rust(str(base / "tab-separated.rs")) + "] mod tab_separated;\ntype ClipboardError = &'static str; fn invalid(value: &'static str) -> ClipboardError { value }\n" + old + exhaustive + "\nfn main() {\n" + "\n".join(checks) + '\ncompare(&mut String::new(), 5); println!("TSV cursor matches independent Python CSV fixture and 9,331 retained-parser cases");\n}'
binary = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/xlsx-tsv-oracle"
subprocess.run(["rustc", "--edition=2021", "-o", str(binary), "-"], input=source, text=True, check=True, timeout=60)
subprocess.run([str(binary)], check=True, timeout=20)
