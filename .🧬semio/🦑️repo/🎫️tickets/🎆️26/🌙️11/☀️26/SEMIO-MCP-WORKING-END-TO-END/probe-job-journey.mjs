import assert from "node:assert/strict";

export async function runProbeJob(runId, call, read) {
  const artifactId = `probe-job-${runId}`;
  const created = await call("artifact_create", { artifactId, kind: "os.agent.probe/v1" });
  assert.notEqual(created.isError, true);
  const result = created.structuredContent;
  assert.equal(result?.status, "SUCCEEDED");
  assert.equal(result.artifactId, artifactId);
  assert.equal(result.kind, "os.agent.probe/v1");
  assert.equal(typeof result.jobId, "string");
  assert.equal(typeof result.jobHandle, "string");
  assert(result.jobId.length && result.jobHandle.length);
  assert.notEqual(result.jobId, result.jobHandle);
  const got = await call("job_get", {jobHandle: result.jobHandle});
  assert.notEqual(got.isError, true);
  assert.equal(got.structuredContent?.jobId, result.jobId);
  assert.equal(got.structuredContent?.kind, "artifact.create");
  assert.equal(got.structuredContent?.status, "SUCCEEDED");
  const uri = `semio://job/${result.jobHandle}`;
  const resource = await read(uri);
  assert.equal(resource.contents?.length, 1);
  assert.equal(resource.contents[0].uri, uri);
  assert.deepEqual(JSON.parse(resource.contents[0].text), got.structuredContent);
  const raw = await call("job_get", {jobHandle: result.jobId});
  assert.equal(raw.isError, true);
  assert.equal(raw.structuredContent?.code, "NOT_FOUND");
  const cancelled = await call("job_cancel", {jobHandle: result.jobHandle});
  assert.equal(cancelled.isError, true);
  assert.equal(cancelled.structuredContent?.code, "PRECONDITION_FAILED");
  const after = await call("job_get", {jobHandle: result.jobHandle});
  assert.notEqual(after.isError, true);
  assert.deepEqual(after.structuredContent, got.structuredContent);
  return {journey: "probe-job", artifactId, distinctJobIdentity: true, snapshotUnchanged: true, status: got.structuredContent.status, rawIdRefusal: raw.structuredContent.code, terminalCancelRefusal: cancelled.structuredContent.code};
}
