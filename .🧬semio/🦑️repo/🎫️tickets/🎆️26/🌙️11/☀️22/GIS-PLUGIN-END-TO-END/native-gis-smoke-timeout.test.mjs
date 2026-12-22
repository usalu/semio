import { test } from "node:test";
import assert from "node:assert/strict";
import { requestTimeoutMs, cancellationFrame, requestParams, matchingProgress, catalogDiscoveryTiming, catalogTargetArguments } from "./native-gis-smoke-timeout.mjs";

test("ordinary calls stay bounded while cold GIS operations have ten minutes", () => {
  assert.equal(requestTimeoutMs("initialize", {}), 75_000);
  assert.equal(requestTimeoutMs("initialize", {}, true), 180_000);
  assert.equal(requestTimeoutMs("tools/list", {}, true), 75_000);
  assert.equal(requestTimeoutMs("tools/call", { name: "capabilities_search" }), 75_000);
  for (const name of ["artifact_create", "artifact_open", "artifact_validate", "inference_run", "action_invoke"]) assert.equal(requestTimeoutMs("tools/call", { name }), 600_000);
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

test("an admitted cold smoke can await publication while ordinary smoke stays bounded", () => {
  assert.deepEqual(catalogDiscoveryTiming([]), {runSmoke: false, delayMs: 45_000, waitMs: 0});
  assert.deepEqual(catalogDiscoveryTiming(["--smoke"]), {runSmoke: true, delayMs: 3_000, waitMs: 120_000});
  assert.deepEqual(catalogDiscoveryTiming(["--wait-fresh"]), {runSmoke: false, delayMs: 45_000, waitMs: Infinity});
  assert.deepEqual(catalogDiscoveryTiming(["--smoke", "--wait-fresh"]), {runSmoke: true, delayMs: 15_000, waitMs: Infinity});
});


test("explicit catalog authority is passed only with the selected catalog", () => {
  const target = "@semio-tech/s-dev-composition:generate";
  assert.deepEqual(catalogTargetArguments("/catalog", []), []);
  assert.deepEqual(catalogTargetArguments("/catalog", [`--catalog-target=${target}`]), ["--catalog-target", target]);
  assert.throws(() => catalogTargetArguments(undefined, [`--catalog-target=${target}`]));
  assert.throws(() => catalogTargetArguments("/catalog", ["--catalog-target=invalid"]));
  assert.throws(() => catalogTargetArguments("/catalog", [`--catalog-target=${target}`, `--catalog-target=${target}`]));
});
