import { Database } from "bun:sqlite";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
const dir = import.meta.dir, output = join(dir, "🗑️generated"), paths = process.argv.slice(2);
const rows = JSON.parse(await readFile(join(dir, "xlsx-selection-cases.json"), "utf8"));
const db = new Database(":memory:");
const select = db.query("SELECT cast(key as integer) AS position FROM json_each(?1) WHERE value = 1 ORDER BY CASE key WHEN ?2 THEN 0 WHEN ?3 THEN 1 WHEN ?4 THEN 2 ELSE 3 END, key LIMIT 1");
for (const row of rows) {
  const lexical = row.active.replace(/^[ \t\r\n]+|[ \t\r\n]+$/gu, "");
  const saved = /^\+?\d+$/u.test(lexical) && Number(lexical) <= 4294967295 ? Number(lexical) : null;
  const index = value => value == null ? null : Number(value.slice(3)) - 1;
  const visibility = JSON.stringify(row.visible);
  const initial = select.get(visibility, saved, null, null)?.position ?? null;
  const result = select.get(visibility, index(row.pin), index(row.navigator), initial)?.position ?? null;
  if (initial !== row.initial || result !== row.resolved) throw Error(JSON.stringify(row));
}
db.close();
const opt = value => value === null ? "None" : "Some(" + JSON.stringify(value) + ")";
const rustText = value => JSON.stringify(value).replaceAll("\\r", "\\r").replaceAll("\\n", "\\n");
const table = rows.map(row => {
  const options = row.visible.map((_, index) => "(" + JSON.stringify("rId" + (index + 1)) + ".into(), String::new())").join(", ");
  return "  {\n    let index: Vec<(String, String)> = vec![" + options + "];\n    let visibility = &[" + row.visible.join(", ") + "];\n    let initial = active_tab::select(visibility, active_tab::parse(" + rustText(row.active) + "));\n    assert_eq!(initial, " + opt(row.initial) + ");\n    assert_eq!(viewer_visible::resolve(&index, visibility, " + opt(row.pin) + ", " + opt(row.navigator) + ", initial), " + opt(row.resolved) + ");\n  }";
});
await mkdir(output, { recursive: true });
await writeFile(join(output, "xlsx-selection-probe.rs"), paths.map((path, i) => "#[path = " + JSON.stringify(resolve(path)) + "]\nmod " + ["active_tab", "viewer_visible"][i] + ";").join("\n") + "\n#[test]\nfn shared_worksheet_selection_vectors() {\n" + table.join("\n") + "\n}\n");
console.log(rows.length + " worksheet selection vectors matched the SQLite oracle");
