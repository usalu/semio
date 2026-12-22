import assert from "node:assert/strict";
import { test } from "node:test";
import { verifyNativeGisEdit, nativeGisEdits } from "./native-gis-edit-smoke.mjs";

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
