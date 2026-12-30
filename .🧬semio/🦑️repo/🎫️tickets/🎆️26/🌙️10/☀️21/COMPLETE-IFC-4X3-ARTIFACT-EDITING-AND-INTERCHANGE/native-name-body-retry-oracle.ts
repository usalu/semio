import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import cloneDeep from "lodash/cloneDeep.js";
import isEqual from "lodash/isEqual.js";

const root = process.cwd();
const ticket = root + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE";
const cases = JSON.parse(await readFile(ticket + "/native-name-body-retry-cases.json", "utf8"));
const body = JSON.parse(await readFile(root + "/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-stage-body-cases.json", "utf8"));
const validate = new Ajv().compile({type:"object",required:["schemaVersion","cases"],properties:{schemaVersion:{const:1},cases:{type:"array",minItems:3,items:{type:"object",required:["id","token","schedule","copies"],properties:{token:{type:"object",required:["action","generation","revision","window"]},schedule:{type:"array",minItems:1,items:{enum:["copy","advance","both","none"]}},copies:{const:6}}}}}});
assert(validate(cases));
for (const row of cases.cases) {
  const original = cloneDeep(row.token);
  const expected = [original.action, original.generation, original.revision, original.window, "0", "0"];
  const resident = Array(6).fill(null);
  let phase = 0, copies = 0, turns = 0;
  while (phase < resident.length && turns < 1000) {
    const grant = row.schedule[turns++ % row.schedule.length];
    if (resident[phase] === null && (grant === "copy" || grant === "both")) { resident[phase] = cloneDeep(expected[phase]); copies++; }
    if (resident[phase] !== null && (grant === "advance" || grant === "both")) phase++;
  }
  assert.equal(phase, 6, row.id);
  assert.equal(copies, row.copies, row.id);
  assert(isEqual(resident, expected), row.id);
  assert(isEqual(row.token, original), row.id);
  assert.deepEqual(resident.map(value => Buffer.from(value).toString("hex")), expected.map(value => Buffer.from(value).toString("hex")), row.id);
  const draft = {entityId:"16",baseName:"Demo Wall",name:"Selected Wall",expectedRevision:original.revision,instanceId:7};
  const commit = Object.fromEntries(Object.entries(draft).filter(([key]) => key !== body.displayOnly));
  assert.deepEqual(Object.keys(commit).sort(), [...body.commitKeys].sort(), row.id);
  assert.equal(commit.expectedRevision, original.revision, row.id);
}
console.log(cases.cases.length + " neutral partial-grant Name body retry cases passed; Rust was not executed");
