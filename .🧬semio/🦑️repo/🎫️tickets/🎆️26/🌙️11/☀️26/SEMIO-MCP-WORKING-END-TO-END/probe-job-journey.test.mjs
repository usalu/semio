import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";
import { runProbeJob } from "./probe-job-journey.mjs";

const fixture = JSON.parse(readFileSync(new URL("./probe-job-cases.json", import.meta.url), "utf8"));
function fake(name) {
  const calls = [];
  const id = "job-internal", handle = name === "same-id" ? id : "job-handle";
  const artifactId = "probe-job-example";
  const snapshot = { jobId: id, kind: fixture.jobKind, status: fixture.status, cancelRequested: false, result: {artifactId} };
  let gets = 0;
  const call = async (tool, args) => {
    calls.push([tool, args]);
    if (tool === "artifact_create") {
      assert.deepEqual(args, {artifactId, kind: fixture.probeSchema});
      return {structuredContent: {artifactId, kind: fixture.probeSchema, status: fixture.status, jobId: id, jobHandle: handle}};
    }
    if (tool === "job_get" && args.jobHandle === handle) {
      gets++;
      return {structuredContent: name === "changed-snapshot" && gets === 2 ? {...snapshot, cancelRequested: true} : snapshot};
    }
    if (tool === "job_get" && args.jobHandle === id) return name === "raw-accepted" ? {structuredContent: snapshot} : {isError: true, structuredContent: {code: fixture.rawIdRefusal}};
    if (tool === "job_cancel" && args.jobHandle === handle) return name === "terminal-cancel-accepted" ? {structuredContent: snapshot} : {isError: true, structuredContent: {code: fixture.terminalCancelRefusal}};
    throw new Error(`unexpected call ${tool}`);
  };
  const read = async uri => ({contents: [{uri, text: JSON.stringify(name === "wrong-resource" ? {...snapshot, jobId: "wrong"} : snapshot)}]});
  return {call, read, calls};
}
for (const row of fixture.cases) test(row.name, async () => {
  const port = fake(row.name);
  if (row.pass) {
    const result = await runProbeJob("example", port.call, port.read);
    assert.equal(result.status, fixture.status);
    assert.deepEqual(port.calls.map(([tool]) => tool), ["artifact_create", "job_get", "job_get", "job_cancel", "job_get"]);
  } else await assert.rejects(runProbeJob("example", port.call, port.read));
});

test("census publishes evidence only after every requested journey succeeds", () => {
  const census = readFileSync(new URL("./capability-census.mjs", import.meta.url), "utf8");
  const execute = census.indexOf("await runProbeJob(");
  const record = census.indexOf("if (catalogIds) writeFileSync(");
  const report = census.indexOf("console.info(JSON.stringify(");
  const describe = census.indexOf("await client.callTool({ name: \"capabilities_describe\"");
  assert(execute >= 0 && describe > execute && record > describe && report > record);
  assert(census.includes("const folder = mkdtempSync("));
});
