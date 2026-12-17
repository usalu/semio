/** 🧪️ Compares captured browser outcomes to the neutral Paste remapping law using Ajv. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const [baselinePath, ...candidatePaths] = process.argv.slice(2);
assert(baselinePath && candidatePaths.length);
const load = async path => JSON.parse(await readFile(path, "utf8"));
const contract = await load(new URL("./draw-paste-remapping-law.json", import.meta.url));
const agnostic = new Ajv({ strict: true }).compile({ const: contract });
const baseline = await load(baselinePath);
assert.equal(baseline.observations.oldChord.openedPaste, true);
assert.equal(baseline.observations.newChord.layers, contract.newChord.layers);
assert.equal(agnostic({ ...contract, oldChord: baseline.observations.oldChord }), false);
for (const path of candidatePaths) {
  const { outcome, errors, observations } = await load(path);
  const { oldChord, newChord, reset, guestBefore, guestAfter } = observations;
  assert.equal(outcome, "passed");
  assert.deepEqual(errors, []);
  assert.equal(guestBefore, guestAfter);
  assert.equal(agnostic({ oldChord, newChord, reset }), true, JSON.stringify(agnostic.errors));
}
console.log("Ajv rejected the stale baseline and matched the neutral law for", candidatePaths.length, "candidate runs");
