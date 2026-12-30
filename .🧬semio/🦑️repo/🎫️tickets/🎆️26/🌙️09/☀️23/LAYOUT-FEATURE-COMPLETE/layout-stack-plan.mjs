/** 🧾️ Compares the authored restacking planner with mutable stack positions maintained by SQLite. */
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Database} from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗂️order-selection";
const fixtures = JSON.parse(readFileSync(join(owner, "🧪️tests/stack-plan.json"), "utf8"));
const directions = ["front","forward","backward","back"];
const cases = [...fixtures];
for (let layers = 0; layers < 32; layers++) {
  const rows = Array.from({length:5}, (_, i) => (layers & (1 << i)) ? "a" : "b");
  for (let selection = 0; selection < 32; selection++) {
    const selected = rows.flatMap((_, i) => selection & (1 << i) ? [i] : []);
    for (const direction of directions) cases.push({layers:rows, selected, direction});
  }
}
const wide = 512;
for (const direction of directions) {
  cases.push({layers:Array.from({length:wide}, (_, i) => String(i % 7)),selected:Array.from({length:wide - 7}, (_, i) => i + 3),direction});
}

const sql = new Database(":memory:");
sql.exec("CREATE TABLE stack(id INTEGER PRIMARY KEY, at INTEGER, layer TEXT, moving INTEGER)");
const read = sql.query("SELECT at, layer FROM stack WHERE id=?");
const rows = sql.query("SELECT id FROM stack WHERE moving=1 ORDER BY id");
const adjacent = sql.query("SELECT at FROM stack WHERE layer=?1 AND moving=0 AND (at-?2)*?3>0 ORDER BY abs(at-?2) LIMIT 1");
const move = sql.query("UPDATE stack SET at=CASE WHEN id=?1 THEN ?3 WHEN at BETWEEN min(?2,?3) AND max(?2,?3) THEN at+?4 ELSE at END");
const add = sql.query("INSERT INTO stack VALUES(?1,?1,?2,?3)");
for (const row of cases) {
  sql.exec("DELETE FROM stack");
  const selected = new Set(row.selected);
  row.layers.forEach((layer, id) => add.run(id, layer, Number(selected.has(id))));
  const order = rows.all().map(({id}) => id);
  if (row.direction === "forward" || row.direction === "back") order.reverse();
  const moves = [];
  for (const id of order) {
    const {at, layer} = read.get(id);
    const target = row.direction === "front" ? row.layers.length - 1 : row.direction === "back" ? 0
      : adjacent.get(layer, at, row.direction === "forward" ? 1 : -1)?.at;
    if (target === undefined || target === at) continue;
    moves.push([id, target]);
    move.run(id, at, target, Math.sign(at - target));
  }
  if (row.moves) assert.deepEqual(moves, row.moves, JSON.stringify(row));
  row.moves = moves;
}
sql.close();

const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const body = source.match(/^fn stack_plan\b[\s\S]*?^\}/mu)?.[0];
assert.ok(body, "the release command needs an independently testable stack planner");
const generated = fileURLToPath(new URL("./🗑️generated/layout-stack-plan", import.meta.url));
mkdirSync(generated, {recursive:true});
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "stack-plan.exe" : "stack-plan");
const input = cases.map(row => [
  row.direction,
  row.layers.join(","),
  row.selected.join(","),
].join("|")).join("\n");
writeFileSync(rust, `use std::{collections::HashMap, io::{self, Read}};
${body}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let fields = line.split('|').collect::<Vec<_>>();
        let mut layers = fields[1].split(',').filter(|layer| !layer.is_empty()).map(|layer| (layer, false)).collect::<Vec<_>>();
        for id in fields[2].split(',').filter(|id| !id.is_empty()) {
            layers[id.parse::<usize>().unwrap()].1 = true;
        }
        let front = matches!(fields[0], "front" | "forward");
        let to_edge = matches!(fields[0], "front" | "back");
        let moves = stack_plan(&layers, front, to_edge);
        println!("{}", moves.iter().map(|(id, at)| format!("{id}:{at}")).collect::<Vec<_>>().join(","));
    }
}
`);
execFileSync("rustc", ["--edition=2024","-O",rust,"-o",binary]);
const results = execFileSync(binary, {encoding:"utf8", input}).split(/\r?\n/u);
for (const [at, row] of cases.entries()) {
  assert.equal(results[at], row.moves.map(pair => pair.join(":")).join(","), JSON.stringify(row));
}
console.log(JSON.stringify({cases:cases.length, largestStack:wide, moves:cases.reduce((sum,row) => sum + row.moves.length, 0)}));
