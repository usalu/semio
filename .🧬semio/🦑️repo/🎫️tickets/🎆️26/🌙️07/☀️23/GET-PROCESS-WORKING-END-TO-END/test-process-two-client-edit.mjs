/** 🧪 Validate the shared report vectors with the independent Ajv schema runner. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const vectors = JSON.parse(readFileSync(new URL("./process-two-client-edit.json", import.meta.url), "utf8"));
const committedPair = { type: "array", minItems: 2, maxItems: 2, items: [
  { type: "integer", minimum: 0 }, { type: "integer", exclusiveMinimum: { $data: "1/0" } },
] };
const replay = { type: "array", minItems: 2, maxItems: 2, items: [
  { type: "string", minLength: 1 }, { const: { $data: "1/0" } },
] };
const typedReadings = [
  ["initial", []], ["after-a", ["stage-a"]], ["after-b", ["stage-a", "stage-b"]],
  ["after-a-undo", ["stage-b"]], ["after-b-undo", []], ["after-b-redo", ["stage-b"]], ["reload", ["stage-b"]],
];
const typedStages = {
  type: "array", minItems: typedReadings.length, maxItems: typedReadings.length,
  items: typedReadings.map(([stage, ids]) => {
    const steps = ids.map((id, index) => ({ index, id, kind: "Cut" }));
    const rows = side => [{ visible: true, role: "editor", space: "space", document: "document",
      instance: `${side}-instance`, window: `${side}-window` }];
    const binding = { a: rows("a"), b: rows("b") };
    return { const: { stage, spaceId: "space", documentId: "document", a: steps, b: steps, binding } };
  }),
};
const details = {
  "Process Add Step state converges": { stages: typedStages },
  "A edits → B sees": { verb: { const: "addStep" }, a: { type: "string", minLength: 1 },
    b: { const: { $data: "1/a" } }, hubHead: committedPair },
  "A undoes own (B's stays)": { hubHead: committedPair },
  "reload converges": { settled: replay, afterReload: { const: { $data: "1/settled" } },
    hubHead: { type: "integer" } },
};
const checked = Object.fromEntries(Object.keys(vectors.report.rows[0].checks).map((name) => {
  const values = details[name];
  const properties = { pass: { const: true }, ...(values && { detail: {
    type: "object", required: Object.keys(values), properties: values,
  } }) };
  return [name, { type: "object", required: Object.keys(properties), properties }];
}));
const row = { kindId: { const: "3d.process" }, plugin: { const: "process" },
  artifactId: { type: "string", minLength: 1 }, pass: { const: true },
  faults: { const: { A: [], B: [] } }, checks: { type: "object", required: Object.keys(checked), properties: checked } };
const properties = {
  kinds: { const: ["3d.process"] },
  rows: { type: "array", minItems: 1, maxItems: 1, items: {
    type: "object", required: Object.keys(row), properties: row,
  } },
};
const validate = new Ajv({ $data: true, strictTuples: false }).compile({
  type: "object", required: Object.keys(properties), properties,
});
const reconnect = JSON.parse(readFileSync(new URL("./process-two-client-reconnect.json", import.meta.url), "utf8"));
const offlineCheck = "B edits while A disconnected";
const resumedCheck = "A edits after reconnect";
const reconnectChecks = reconnect.report.rows[0].checks;
const reconnectDetails = {
  "A responsive during outage": { artifactId: { const: "document" } },
  [offlineCheck]: { artifactId: { const: "document" }, verb: { const: "addStep" }, hubHead: committedPair },
  "same artifact catches up": { artifactId: { const: "document" } },
  [resumedCheck]: { artifactId: { const: "document" }, verb: { const: "addStep" }, hubHead: {
    ...committedPair,
    items: [{ type: "integer", minimum: { $data: "/rows/0/checks/" + offlineCheck + "/detail/hubHead/1" } }, committedPair.items[1]],
  } },
  "Process Add Step reconnects": { stages: { const: reconnectChecks["Process Add Step reconnects"].detail.stages } },
};
const checkedReconnect = Object.fromEntries(Object.keys(reconnectChecks).map(name => {
  const values = reconnectDetails[name];
  const properties = { pass: { const: true }, ...(values && { detail: {
    type: "object", required: Object.keys(values), properties: values,
  } }) };
  return [name, { type: "object", required: Object.keys(properties), properties }];
}));
const reconnectRow = { ...row, checks: { type: "object", required: Object.keys(checkedReconnect), properties: checkedReconnect } };
const reconnectProperties = {
  ...properties,
  journey: { const: "reconnect" },
  rows: { ...properties.rows, items: { type: "object", required: Object.keys(reconnectRow), properties: reconnectRow } },
};
const validateReconnect = new Ajv({ $data: true, strictTuples: false }).compile({
  type: "object", required: Object.keys(reconnectProperties), properties: reconnectProperties,
});

for (const [suite, verify] of [[vectors, validate], [reconnect, validateReconnect]]) {
  for (const fixture of suite.cases) {
    const report = structuredClone(suite.report);
    if (fixture.path.length > 0) {
      const parent = fixture.path.slice(0, -1).reduce((at, key) => at[key], report);
      parent[fixture.path.at(-1)] = fixture.value;
    }
    assert.equal(verify(report), fixture.accepted, String(fixture.name));
  }
}
console.log(vectors.cases.length + " edit and " + reconnect.cases.length + " reconnect report vectors agreed with Ajv");
