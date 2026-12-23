import assert from "node:assert/strict";
import { test } from "node:test";
import { verifyNativeGisEdit, verifyNativeGisReopen, nativeGisEdits } from "./native-gis-edit-smoke.mjs";
import reopenExpectations from "./native-gis-reopen-smoke-fixture.json" with { type: "json" };

const before = "a".repeat(64), after = "b".repeat(64);
const server = (digest, valid = true, status = "SUCCEEDED") => {
  const calls = [];
  const call = async (name, args) => {
    calls.push([name, args]);
    if (name === "action_invoke") return { status };
    if (name === "artifact_snapshot") return { untrusted: { provenance: { revision: { contentSha256: digest } } } };
    if (name === "artifact_validate") return { valid };
    throw Error(name);
  };
  return { call, calls };
};

for (const kind of Object.keys(nativeGisEdits)) {
  test(kind + " edit changes and validates the body", async () => {
    const { call, calls } = server(after);
    const result = await verifyNativeGisEdit(call, kind, "fixture", before);
    assert.equal(result.afterSha256, after);
    assert.deepEqual(calls.map(([name]) => name), ["action_invoke", "artifact_snapshot", "artifact_validate"]);
    assert.equal(calls[0][1].capabilityId, nativeGisEdits[kind].capabilityId);
    assert.deepEqual(calls[0][1].target, { artifactRef: "fixture" });
  });
  test(kind + " edit that leaves the body unchanged is refused", async () => {
    await assert.rejects(verifyNativeGisEdit(server(before).call, kind, "fixture", before));
  });
  test(kind + " edit that breaks the pair is refused", async () => {
    await assert.rejects(verifyNativeGisEdit(server(after, false).call, kind, "fixture", before));
  });
  test(kind + " failed invocation is refused", async () => {
    await assert.rejects(verifyNativeGisEdit(server(after, true, "FAILED").call, kind, "fixture", before));
  });
}

const reopenedHost = (kind, stored, counts) => {
  const calls = [], remaining = [...counts];
  let digest = stored;
  const call = async (name, args) => {
    calls.push(name);
    if (name === "artifact_open") return { artifactKind: kind };
    if (name === "artifact_snapshot") return { untrusted: { provenance: { revision: { contentSha256: digest } } } };
    if (name === "inference_run") return { status: "SUCCEEDED", payload: { positionCount: remaining.shift() } };
    if (name === "action_invoke") { digest = "c".repeat(64); return { status: "SUCCEEDED" }; }
    if (name === "artifact_validate") return { valid: true };
    throw Error(name);
  };
  return { call, calls };
};

for (const [kind, { positionCounts }] of Object.entries(reopenExpectations)) {
  const counts = positionCounts ? [positionCounts.edited, positionCounts.editedAfterReopen] : [];
  test(kind + " reopened document holds the edit", async () => {
    const { call, calls } = reopenedHost(kind, after, counts);
    assert.equal((await verifyNativeGisReopen(call, kind, "fixture", after)).contentSha256, after);
    assert.deepEqual(calls, positionCounts ? ["artifact_open", "artifact_snapshot", "inference_run", "action_invoke", "artifact_snapshot", "artifact_validate", "inference_run"] : ["artifact_open", "artifact_snapshot"]);
  });
  test(kind + " reopened document that lost the edit is refused", async () => {
    await assert.rejects(verifyNativeGisReopen(reopenedHost(kind, before, counts).call, kind, "fixture", after));
  });
  if (!positionCounts) continue;
  test(kind + " reopened document without the added feature is refused", async () => {
    await assert.rejects(verifyNativeGisReopen(reopenedHost(kind, after, [positionCounts.created]).call, kind, "fixture", after));
  });
  test(kind + " edit after reopening that drops the earlier one is refused", async () => {
    await assert.rejects(verifyNativeGisReopen(reopenedHost(kind, after, [positionCounts.edited, positionCounts.edited]).call, kind, "fixture", after));
  });
}
