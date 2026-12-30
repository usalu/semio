import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { splitStartupWitness } from "./split-startup-witness.mjs";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
const fixture = JSON.parse(readFileSync(new URL("./split-startup-cases.json", import.meta.url)));
const Ajv = createRequire(process.cwd() + "/package.json")("ajv");
const validate = new Ajv().compile(JSON.parse(readFileSync(new URL("./split-startup-cases.schema.json", import.meta.url))));
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const base = "/🔌️plugin-modules/", pdf = base + "📘️stdio-pdf/", parent = base + "🗄️stdio/";
const component = "semio_hub_stdio_pdf_1_7_editor_prototype_component";
const route = (path, changes = {}) => ({ path: encodeURI(path), method: "GET", target: "worker", done: "complete", status: 200, cached: false, wireBytes: 100, ...changes });
const job = { name: "startup", script: "sweep-startup-transfer.ts", args: [] };
let accepted;
for (const c of fixture.cases) {
  const routes = [route(pdf + "🌉️bridge.js"), route(pdf + component + ".js")];
  if (c.pdf !== "missing-core") routes.push(route(pdf + component + ".core.wasm.gz.bin", c.pdf === "head-core" ? {method:"HEAD"} : {}));
  if (c.pdf === "failed-extra") routes.push(route(pdf + "other.js", {status:404}));
  if (c.parent !== "absent") routes.push(route(parent + "🔣️.json", c.parent === "failed" ? {status:404} : c.parent === "pending" ? {done:"pending",status:0} : {}));
  const capture = { routes, dropped:c.dropped ?? 0, workerLanes:c.workerLanes ?? 1, errors:c.errors ?? [] };
  const result = splitStartupWitness(capture);
  assert.equal(result.pass, c.expect, c.id);
  const bytes = routes.filter(row => row.done === "complete" && !row.cached).reduce((sum, row) => sum + row.wireBytes, 0);
  const evidence = { bootMs: 2000, openedMs: 2400, opened: { ...capture, totals: { workerWireBytes: bytes } },
    faults: [], splitOwner: { pass:true, reason:"observed" } };
  const report = [{ step: "Cold startup and first PDF open recorded", pass:true, evidence }];
  assert.equal(validateJobEvidence(job, report).pass, c.expect, c.id);
  if (c.expect) accepted = report;
}
assert.equal(splitStartupWitness({ routes: [], dropped: 0, errors: [], workerLanes: 1 }).pass, false);
for (const [field, value] of [["openedMs", 1], ["faults", ["console failure"]], ["splitOwner", {}]]) {
  const update = structuredClone(accepted);
  update[0].evidence[field] = value;
  assert.equal(validateJobEvidence(job, update).pass, false, field);
}
const inaccurate = structuredClone(accepted);
inaccurate[0].evidence.opened.totals.workerWireBytes += 1;
assert.equal(validateJobEvidence(job, inaccurate).pass, false);
assert.equal(validateJobEvidence({ ...job, name: "other" }, accepted).pass, false);
console.log("split startup: " + fixture.cases.length + " route cases passed in both validators, with five journey admission controls");
