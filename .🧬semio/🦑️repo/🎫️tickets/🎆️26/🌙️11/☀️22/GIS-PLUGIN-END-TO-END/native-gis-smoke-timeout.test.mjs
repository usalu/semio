import { test } from "node:test";
import assert from "node:assert/strict";
import { requestTimeoutMs, cancellationFrame, requestParams, matchingProgress } from "./native-gis-smoke-timeout.mjs";

test("ordinary calls stay bounded while cold GIS operations have ten minutes", () => {
  assert.equal(requestTimeoutMs("initialize", {}), 75_000);
  assert.equal(requestTimeoutMs("tools/call", { name: "capabilities_search" }), 75_000);
  for (const name of ["artifact_create", "artifact_open", "artifact_validate", "inference_run"]) assert.equal(requestTimeoutMs("tools/call", { name }), 600_000);
  assert.equal(requestTimeoutMs("other", { name: "artifact_create" }), 75_000);
});

test("deadline cancellation identifies the exact request without a response id", () => {
  assert.deepEqual(cancellationFrame(42), { jsonrpc: "2.0", method: "notifications/cancelled", params: { requestId: 42, reason: "Request deadline exceeded" } });
});

test("expensive request progress is scoped to the in-flight token", () => {
  assert.deepEqual(requestParams("tools/call", { name: "artifact_create", arguments: {} }, 12), { name: "artifact_create", arguments: {}, _meta: { progressToken: 12 } });
  assert.deepEqual(requestParams("tools/call", { name: "capabilities_search" }, 13), { name: "capabilities_search" });
  const active = new Map([[12, { progress: true }]]);
  assert.deepEqual(matchingProgress({ method: "notifications/progress", params: { progressToken: 12, progress: 5, total: 10, message: "activating", secret: "discard" } }, active), { progressToken: 12, progress: 5, total: 10, message: "activating" });
  assert.equal(matchingProgress({ method: "notifications/progress", params: { progressToken: 13, progress: 1 } }, active), undefined);
  assert.equal(matchingProgress({ method: "other", params: { progressToken: 12 } }, active), undefined);
});
