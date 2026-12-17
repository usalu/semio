import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv from "./🗑️generated/hub-unit/node_modules/ajv/dist/ajv.js";
import { liveReleaseSelectionAcceptedV1, pinnedReleaseRefusalsV1 } from "../../../../../../../🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🟦️.ts";
import ingress from "../../../../../../../🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🔣️cases.json";
import ingressSchema from "../../../../../../../🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🧬️cases.json";
import { CAD_ROOT_COMPLETION_MARKER_V1, completeOwnedCadRootV1, requireCadRootCompletionV1 } from "../../../../../../../🌎️hub/🧪️testing/🎛️run/🧾️completion/🟦️.ts";
import completion from "../../../../../../../🌎️hub/🧪️testing/🎛️run/🧾️completion/🧪️tests/🔣️.json";
import completionSchema from "../../../../../../../🌎️hub/🧪️testing/🎛️run/🧾️completion/🧬️schema/🔣️.json";

const ajv = new Ajv({ strict: true });
assert.equal(ajv.validate(ingressSchema, ingress), true);
assert.equal(ajv.validate(completionSchema.definitions.Cases, completion), true);

using database = new Database(":memory:");
const roots = database.query("select ?1 = 'release' and coalesce(?2,'on') not in ('off','0','false') and ?3 = 1 and ?4 = ?5 and ?4 = ?6 and ?4 = ?7 as accepted");
for (const row of ingress.contexts) {
  assert.equal(Boolean(roots.get(row.mode, row.snapshot, Number(row.marker), ...row.roots).accepted), row.valid);
  const observed = { role: "build-orchestration", selection: ["nx", "run", "os-hub-ts:test-authenticated-cad"], buildMode: row.mode, snapshotMode: row.snapshot ?? undefined, snapshotMarker: row.marker, roots: row.roots, gate: "1" };
  assert.equal(pinnedReleaseRefusalsV1(observed).length === 0, row.valid);
}

for (const row of ingress.selections) assert.equal(liveReleaseSelectionAcceptedV1(row.args), row.valid);

for (const row of completion.cases) {
  const lines = row.output.split(/\r?\n/u);
  assert.equal(lines.filter((line) => line === CAD_ROOT_COMPLETION_MARKER_V1).length === 1, row.accepted);
  if (row.accepted) assert.doesNotThrow(() => requireCadRootCompletionV1(row.output));
  else assert.throws(() => requireCadRootCompletionV1(row.output));
}

const output = [];
const write = (line) => output.push(line);
await assert.rejects(completeOwnedCadRootV1(async () => { throw Error("fixture failure"); }, write), /fixture failure/u);
assert.deepEqual(output, []);
await completeOwnedCadRootV1(async () => { assert.deepEqual(output, []); }, write);
assert.deepEqual(output, [`${CAD_ROOT_COMPLETION_MARKER_V1}\n`]);

console.log(`Passed ${ingress.contexts.length} ingress contexts, ${ingress.selections.length} target selections, ${completion.cases.length} completion fixtures, and completion ordering.`);
