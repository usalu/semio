import { test } from "node:test";
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./🧫️projection-retirement.json" with { type: "json" };

const projection = "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️projection/";
const read = file => readFileSync(file, "utf8");

test("owned projection retirement keeps the exact selected alias and reply until both settle", () => {
  const oracle = new Database(":memory:");
  try {
    oracle.exec("CREATE TABLE transitions (binding BOOLEAN, pending BOOLEAN)");
    for (const row of fixture.projection) oracle.query("INSERT INTO transitions VALUES (?, ?)").run(Number(row.hasBinding), Number(row.replyPending));
    const states = oracle.query("SELECT NOT (binding OR pending) AS terminal FROM transitions ORDER BY rowid").all();
    assert.deepEqual(states.map(row => Boolean(row.terminal)), fixture.projection.map(row => row.terminal));
  } finally {
    oracle.close();
  }
  assert.match(read(projection + "🦀️.rs"), /pub use retirement::ProjectionRetirement/);
  const production = read(projection + "♻️retirement/🦀️.rs");
  assert.match(production, /RetireOwned for RetainedOwnedProjection<T>/);
  assert.match(production, /self\.projection\.terminal_is_empty\(\) && self\.reply\.is_none\(\) && self\.invocation\.is_none\(\)/);
  assert.match(production, /self\.projection\.close_demand\(body\)/);
  assert.match(production, /self\.projection\.close_work_demand\(body\)/);
  for (const row of fixture.motion) {
    const branch = row.original ? "Some(original)" : "None";
    const regex = new RegExp(branch.replace(/[()]/g, "\\$&") + ", " + String(row.mode === "recover") + "\\) => self\\.projection\\." + row.target + "\\(");
    assert.match(production, regex);
  }
  assert.match(production, /self\.pending|reply\.pending\(\)/);
});
