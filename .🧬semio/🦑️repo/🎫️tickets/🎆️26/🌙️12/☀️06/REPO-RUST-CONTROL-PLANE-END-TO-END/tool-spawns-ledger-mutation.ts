/** 🧪 Captures only the authored ledger prune and render laws from neutral inputs. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {writeFile} from "node:fs/promises";
const root = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn");
const law = await import(join(root, "🟦️.ts"));
const vectors = await Bun.file(join(import.meta.dir, "tool-spawns-ledger-mutation.json")).json();
const output = vectors.plans.map(row => {
  const prior = law.readToolSpawnLedgerV1(row.priorText === undefined ? row.ledger : JSON.parse(row.priorText));
  const next = law.pruneToolSpawnLedgerV1(prior, row.summary, row.acceptNew);
  return {...row, prior: row.priorText ?? JSON.stringify(prior), next, bytes: law.renderToolSpawnLedgerV1(next)};
});
for (const row of vectors.invalid) assert.throws(() => law.readToolSpawnLedgerV1(row.ledger), row.id);
await writeFile(join(import.meta.dir, "🗑️generated", "tool-spawns-ledger-reference.json"),
  JSON.stringify({plans: output, invalid: vectors.invalid}));
console.log(output.length, "authored mutation plans and", vectors.invalid.length, "ledger refusals");
