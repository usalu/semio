import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { oracle, oracleSha256 } from "./jack-golden-overlay-custody.ts";
const gen = join(import.meta.dirname, "🗑️generated");
const seal = await Bun.file(join(gen, "jack-golden-overlay-seal.json")).json();
const pins = await Bun.file(join(gen, "jack-golden-candidate-pins.json")).json();
const rows = new Map([...seal.rows, ...pins.source.files, ...pins.extra].map((x: {path:string;sha256:string}) => [x.path, x.sha256]));
rows.set(oracle, oracleSha256);
const base = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/";
for (const name of ["🦀️.rs", "🧫️fixtures/public-oracle.mjs", "🧫️fixtures/🔣️.json"]) {
  const path = base + name, contents = await readFile(join(seal.overlay, path));
  const hash = createHash("sha256").update(contents).digest("hex");
  assert.equal(hash, rows.get(path), `Missing or changed pin: ${path}`);
  if (name === "🦀️.rs") for (const test of ["sqlite_snapshot_jack_populated_actual_app_public_both_forms", "sqlite_snapshot_jack_populated_public_independent_edit_retirement"]) assert.match(contents.toString(), new RegExp(`async fn ${test}\\(`));
  console.log(JSON.stringify({path, hash}));
}
