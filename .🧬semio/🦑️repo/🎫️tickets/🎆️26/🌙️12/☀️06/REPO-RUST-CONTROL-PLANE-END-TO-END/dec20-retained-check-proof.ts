import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { Database } from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import cases from "./dec20-retained-check-proof.cases.json" with { type: "json" };
import schema from "./dec20-retained-check-proof.schema.json" with { type: "json" };

const digest = value => createHash("sha256").update(value).digest("hex");
const verifyShape = new Ajv({ strict: true }).compile(schema);
const binding = Object.fromEntries(Object.keys(schema.$defs.binding.properties).map(field => [field, digest(field)]));
const unit = digest("repo-library"), producer = digest("same-package-run-custom-build");
const generated = {
  unit, producer, path: "out/schema.rs", bytes: 42, sha256: digest("sha256-observation"), blake3: digest("blake3-observation"),
};
const eventKey = row => JSON.stringify([row.unit, row.producer, row.path]);
const sameRead = (first, next) => eventKey(first) === eventKey(next) &&
  first.bytes === next.bytes && first.sha256 === next.sha256 && first.blake3 === next.blake3;

function observe(changes) {
  const has = flag => changes.includes(flag);
  const proof = {
    version: 1, kind: "retained-release-check", binding: { ...binding },
    attempt: has("stale") ? 1 : 2,
    settlement: { exit: has("exit") ? 101 : 0, cargoTerminal: has("terminal") ? "failure" : "success", streamsDrained: !has("openStreams") },
    coverage: has("generated") ? "verified" : "none",
    units: has("duplicateUnit") ? [unit, unit] : [unit],
    generated: has("generated") && !has("missingRead") ? [{ ...generated }] : [],
  };
  const expected = {
    binding, attempt: 2, requiredUnits: has("newBuildUnit") ? [unit, digest("build-only-target")] : [unit],
    requiredReads: has("generated") ? [{ ...generated }] : [],
    live: !has("revoked"), unconsumed: !has("consumed"), cancelled: has("stopped"), bounded: !has("overBudget"),
  };
  for (const change of changes) if (change.startsWith("binding.")) proof.binding[change.slice(8)] = digest(change);
  if (has("foreignProducer")) proof.generated[0].producer = digest("other-package-run-custom-build");
  if (has("wrongPath")) proof.generated[0].path = "../outside.rs";
  if (has("duplicateRead")) proof.generated.push({ ...generated, sha256: digest("another-observation") });
  const replay = has("generated") && !has("unreadable") ? [{ ...generated }] : [];
  if (has("changedRead")) replay[0].sha256 = digest("physical-file-replaced");
  if (has("changedBlake3")) replay[0].blake3 = digest("dep-info-disagrees");
  const finalized = { cancelled: has("afterStopped"), status: has("buildFailed") ? 101 : 0, artifacts: !has("badArtifacts"), replay: replay.map(row => ({ ...row })) };
  if (has("postBuildDrift")) finalized.replay[0].sha256 = digest("build-produced-different-bytes");
  return { proof, expected, replay, finalized };
}

function decide({ proof, expected, replay, finalized }) {
  const actions = ["hold", "plan", "admit-authored", "check"];
  if (!verifyShape(proof) ||
      !expected.live || !expected.unconsumed || expected.cancelled || !expected.bounded ||
      proof.attempt !== expected.attempt ||
      Object.entries(expected.binding).some(([field, identity]) => proof.binding[field] !== identity) ||
      expected.requiredUnits.some(identity => !proof.units.includes(identity)) ||
      proof.generated.length !== expected.requiredReads.length ||
      new Set(proof.generated.map(eventKey)).size !== proof.generated.length ||
      expected.requiredReads.some(row => !proof.generated.some(observed => eventKey(observed) === eventKey(row))) ||
      proof.generated.some(row => !replay.some(current => sameRead(current, row)))) return actions;
  actions.push("consume", "build");
  if (!finalized.cancelled && finalized.status === 0 && finalized.artifacts &&
      proof.generated.every(row => finalized.replay.some(current => sameRead(current, row)))) actions.push("capture");
  return actions;
}

using oracle = new Database(":memory:");
const evaluate = oracle.query(`
  WITH proof AS (SELECT value AS v FROM json_each($input) WHERE key = 'proof'),
       expected AS (SELECT value AS v FROM json_each($input) WHERE key = 'expected'),
       generated AS (SELECT value AS v FROM proof, json_each(proof.v, '$.generated')),
       required AS (SELECT value AS v FROM expected, json_each(expected.v, '$.requiredReads')),
       observations AS (
         SELECT 'pre' AS phase, value AS v FROM json_each($input, '$.replay')
         UNION ALL
         SELECT 'post', value FROM json_each($input, '$.finalized.replay')
       ),
       mismatched AS (
         SELECT phase, g.v FROM (SELECT 'pre' AS phase UNION ALL SELECT 'post') p, generated g
         WHERE NOT EXISTS (SELECT 1 FROM observations s WHERE s.phase = p.phase AND s.v = g.v)
       ),
       permitted AS (
         SELECT (
           json_extract(expected.v, '$.live') AND json_extract(expected.v, '$.unconsumed')
           AND json_extract(expected.v, '$.bounded') AND NOT json_extract(expected.v, '$.cancelled')
           AND json_extract(proof.v, '$.attempt') = json_extract(expected.v, '$.attempt')
           AND json_extract(proof.v, '$.settlement.exit') = 0
           AND json_extract(proof.v, '$.settlement.cargoTerminal') = 'success'
           AND json_extract(proof.v, '$.settlement.streamsDrained')
           AND NOT EXISTS (
             SELECT key,value FROM json_each(proof.v, '$.binding')
             EXCEPT SELECT key,value FROM json_each(expected.v, '$.binding')
           )
           AND NOT EXISTS (
             SELECT value FROM json_each(expected.v, '$.requiredUnits')
             EXCEPT SELECT value FROM json_each(proof.v, '$.units')
           )
           AND json_array_length(proof.v, '$.units') = (SELECT COUNT(DISTINCT value) FROM json_each(proof.v, '$.units'))
           AND (SELECT COUNT(*) FROM required) = (SELECT COUNT(*) FROM generated)
           AND NOT EXISTS (
             SELECT json_extract(v,'$.unit'), json_extract(v,'$.producer'), json_extract(v,'$.path') FROM required
             EXCEPT
             SELECT json_extract(v,'$.unit'), json_extract(v,'$.producer'), json_extract(v,'$.path') FROM generated
           )
           AND NOT EXISTS (SELECT 1 FROM mismatched WHERE phase = 'pre')
         ) AS build FROM proof, expected
       )
  SELECT build, build AND NOT json_extract($input, '$.finalized.cancelled')
         AND json_extract($input, '$.finalized.status') = 0
         AND json_extract($input, '$.finalized.artifacts')
         AND NOT EXISTS (SELECT 1 FROM mismatched WHERE phase = 'post') AS capture
  FROM permitted
`);

for (const row of cases) {
  const input = observe(row.changes);
  const actions = decide(input);
  const actual = { build: actions.includes("build"), capture: actions.includes("capture") };
  assert.deepEqual(actual, { build: row.build, capture: row.capture }, row.name);
  assert.deepEqual(evaluate.get({ $input: JSON.stringify(input) }), { build: +row.build, capture: +row.capture }, row.name);
  assert.deepEqual(actions, ["hold", "plan", "admit-authored", "check", ...(row.build ? ["consume", "build"] : []), ...(row.capture ? ["capture"] : [])], row.name);
}
const good = observe(["generated"]).proof;
assert.equal(verifyShape(good), true);
assert.equal(verifyShape({ ...good, outputPath: "foreign" }), false);
assert.equal(verifyShape({ ...good, coverage: "none" }), false);
assert.equal(verifyShape({ ...good, generated: [{ ...generated, path: "out//schema.rs" }] }), false);
console.log(`${cases.length} retained check proof cases match the SQLite oracle`);
