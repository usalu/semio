import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
const base = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/";
const fixture = JSON.parse(await readFile(base + "🧪️tests/🔬️unit/axis-directions.json", "utf8"));
const source = await readFile(base + "🦀️.rs", "utf8");
const engine = await readFile("✏️s/🔌️plugins/🀄️wfc/⚙️engine/🧊️grid-3d/🦀️.rs", "utf8");
const mapping = Object.fromEntries([...source.matchAll(/Grid3dDirection::(Right|Left|Top|Bottom|Back|Front) => ([0-5]),/gu)].map(match => [match[1], Number(match[2])]));
const face = engine.match(/Stencil3d::Face6 => vec!\[([^\]]+)\]/u)[1];
const offsets = [...face.matchAll(/\((-?\d+),\s*(-?\d+),\s*(-?\d+)\)/gu)].map(match => match.slice(1).map(Number));
const db = new Database(":memory:");
try {
  const oracle = db.query("SELECT json_extract(?1,'$[' || ?2 || ']') AS offset");
  for (const [direction, expected] of fixture) {
    const row = oracle.get(JSON.stringify(offsets), mapping[direction]);
    assert.deepEqual(JSON.parse(row.offset), expected, direction);
  }
  console.log("six signed world axes agree with the engine Face6 stencil");
} finally { db.close(); }
