import { Database } from "bun:sqlite";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/";
const output = fileURLToPath(new URL("./🗑️generated/native-gumball-gate/", import.meta.url));
const fixture = JSON.parse(await readFile(root + "🧪️tests/🧫️fixtures/🖱️window-utility/🔣️.json", "utf8"));
const source = await readFile(root + "🧩️components/🦀️.rs", "utf8");
const registries = await readFile(root + "🗃️model/🗂️registries/🦀️.rs", "utf8");
function productionFunction(text, name, closingIndent = "") {
  const match = new RegExp("pub fn " + name + "\\(").exec(text);
  if (!match) throw new Error("Missing " + name);
  const end = text.indexOf("\n" + closingIndent + "}", match.index);
  if (end < 0) throw new Error("No closing brace for " + name);
  return text.slice(match.index, end + closingIndent.length + 2);
}

const database = new Database(":memory:");
const oracle = database.query("SELECT CASE WHEN (?1 IS NULL OR ?1 IN ('select','transform')) AND ?2 IS NOT 0 AND ?3 = 1 THEN 1 ELSE 0 END AS result");
const rows = fixture.gumballCases.map((row, i) => {
  const explicit = row.selection.gumballActive;
  const expected = oracle.get(row.utility, explicit === undefined ? null : Number(explicit), Number(row.declaresTransform)).result === 1;
  if (expected !== row.expected) throw new Error("Fixture and independent SQLite oracle disagree at row " + i);
  return "(" + (row.utility === null ? "None" : "Some(" + JSON.stringify(row.utility) + ")") + ", " + (explicit === undefined ? "None" : "Some(" + explicit + ")") + ", " + row.declaresTransform + ", " + expected + ")";
});
database.close();

const program = [
  'const TRANSLATE_SELECTION_ACTION_ID: &str = "translateSelection";',
  'const ROTATE_SELECTION_ACTION_ID: &str = "rotateSelection";',
  'const SCALE_SELECTION_ACTION_ID: &str = "scaleSelection";',
  "pub struct WorldSessionState { active_utility: String, select_utility_armed: bool, declared_action_ids: Vec<String> }",
  "pub struct WorldGumballState { gumball_active: Option<bool> }",
  "impl WorldSessionState { " + productionFunction(registries, "set_window_utility", "    ") + " }",
  ...["world3d_declares_action", "world3d_offers_transform_gumball", "world3d_transform_gumball_is_active"].map(name => productionFunction(source, name)),
  "fn main() {",
  "    let rows = [" + rows.join(", ") + "];",
  "    for (index, (utility, explicit, declares, expected)) in rows.into_iter().enumerate() {",
  '        let mut session = WorldSessionState { active_utility: "select".into(), select_utility_armed: false, declared_action_ids: Vec::new() };',
  "        session.set_window_utility(utility);",
  '        if declares { session.declared_action_ids.push("translateSelection".into()); }',
  "        let gumball = WorldGumballState { gumball_active: explicit };",
  '        assert_eq!(world3d_transform_gumball_is_active(&session, &gumball), expected, "row {index}");',
  "    }",
  '    println!("{} cases match the SQLite oracle", rows.len());',
  "}",
  ""
].join("\n");
await mkdir(output, { recursive: true });
const rust = resolve(output, "law.rs");
const binary = resolve(output, process.platform === "win32" ? "law.exe" : "law");
await writeFile(rust, program);
const compile = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition", "2024", "-o", binary, rust], { stdout: "inherit", stderr: "inherit" });
if (!compile.success) process.exit(compile.exitCode || 1);
const result = Bun.spawnSync([binary], { stdout: "inherit", stderr: "inherit" });
process.exit(result.exitCode);

