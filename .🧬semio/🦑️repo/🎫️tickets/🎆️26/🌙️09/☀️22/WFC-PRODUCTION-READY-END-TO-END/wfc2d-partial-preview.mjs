import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const preview = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/";
const fixture = JSON.parse(await readFile(preview + "🧪️tests/🔬️unit/partial-preview.json", "utf8"));
const db = new Database(":memory:");
try {
  const project = db.query(`
    WITH selected AS (
      SELECT slot.key AS position, slot.value AS id,
        coalesce(json_extract(?2, '$[' || slot.key || ']'),
                 json_extract(?3, '$[' || slot.key || ']')) AS tile
      FROM json_each(?1) AS slot
    )
    SELECT CASE WHEN tile IS NULL THEN id ELSE id || '·' || tile END AS name FROM selected ORDER BY position
  `);
  for (const [source, expected] of [["live", "expectedLive"], ["retained", "expectedRetained"]]) {
    assert.deepEqual(project.all(...[fixture.slots, fixture[source], fixture.pins].map(value => JSON.stringify(value))).map(row => row.name), fixture[expected]);
  }
} finally {
  db.close();
}

const git = Bun.spawnSync(["repo", "tools", "exec", "--light", "git", "--", "show", "HEAD:" + preview + "🦀️.rs"]);
assert.equal(git.exitCode, 0, git.stderr.toString());
const current = await readFile(preview + "🦀️.rs", "utf8");
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const rustc = process.argv[2];
assert.ok(rustc, "Pass the pinned rustc path reported by repo tools exec --light rustup -- which rustc");

const quoted = value => JSON.stringify(value);
const optional = value => value === null ? "None" : `Some(${quoted(value)}.into())`;
const zipped = (field, row) => fixture.slots.map((id, i) => row(quoted(id), fixture[field][i])).join(",");
for (const [name, source, expected] of [["red", git.stdout.toString(), 101], ["green", current, 0]]) {
  const project = source.match(/^pub fn preview_layers_json\([^\n]*\{[\s\S]*?^\}/m)?.[0];
  assert.ok(project, "The production layer projection must exist");
  const program = `
    use std::collections::BTreeMap;
    struct Slot { id: String, pinned_tile_id: Option<String> }
    struct Tile { id: String }
    pub struct Wfc2dSnapshot { slots: Vec<Slot>, tiles: Vec<Tile> }
    pub struct Wfc2dTransient(BTreeMap<String, String>);
    struct Trace { slot_id: String, tile_id: String }
    pub struct Wfc2dFillTickPayload {
      done: bool, assignments: BTreeMap<String, Option<String>>, trace: Vec<Trace>
    }
    fn preview_fit(_: &Wfc2dSnapshot) {}
    fn fitted_slot(slot: &Slot, _: ()) -> &Slot { slot }
    fn assigned_tile<'a>(transient: &'a Wfc2dTransient, slot: &str) -> Option<&'a str> {
      transient.0.get(slot).map(String::as_str)
    }
    fn slot_layers(slot: &Slot, tile: Option<&Tile>, layers: &mut Vec<String>) {
      layers.push(tile.map_or_else(|| slot.id.clone(), |tile| format!("{}·{}", slot.id, tile.id)));
    }
    ${project}
    fn main() {
      let document = Wfc2dSnapshot {
        slots: vec![${zipped("pins", (id, value) => `Slot { id: ${id}.into(), pinned_tile_id: ${optional(value)} }`)}],
        tiles: vec![Tile { id: "room".into() }, Tile { id: "corridor".into() }]
      };
      let retained = Wfc2dTransient([${zipped("retained", (id, tile) => `(${id}.into(), ${quoted(tile)}.into())`)}].into());
      let partial = Wfc2dFillTickPayload {
        done: false,
        assignments: [${zipped("live", (id, tile) => `(${id}.into(), ${optional(tile)})`)}].into(),
        trace: Vec::new()
      };
      assert_eq!(preview_layers_json(&document, &retained, Some(&partial)), ${quoted("[" + fixture.expectedLive.join(",") + "]")});
      assert_eq!(preview_layers_json(&document, &retained, None), ${quoted("[" + fixture.expectedRetained.join(",") + "]")});
    }
  `;
  const binary = generated + `partial-preview-${name}` + (process.platform === "win32" ? ".exe" : "");
  const compile = Bun.spawnSync([rustc, "--edition=2024", "-", "-o", binary], { stdin: new Blob([program]) });
  assert.equal(compile.exitCode, 0, compile.stderr.toString());
  const result = Bun.spawnSync([binary]);
  if (name === "red") assert.match(result.stderr.toString(), /corridor·corridor/u);
  assert.equal(result.exitCode, expected, result.stderr.toString());
  console.log(`${name}: Rust projection exit ${result.exitCode}`);
}
console.log("SQLite matched the live and retained preview expectations");
