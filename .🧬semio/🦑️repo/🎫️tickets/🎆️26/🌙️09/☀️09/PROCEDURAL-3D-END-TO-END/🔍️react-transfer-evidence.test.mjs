import { test } from "node:test";
import assert from "node:assert/strict";
import { probeEnvironment } from "./🔍️watch-evidence.mjs";
import { reactTransferEvidence } from "./🔍️react-transfer-evidence.mjs";

test("transfer evidence requires a fresh exact run, lease and successful completed rows", () => {
  const identity = { id: "new", input: { owner: "alice", logPath: "/serve.log", notBefore: 90, cut: "live" }, lease: { pid: 42, origin: "http://127.0.0.1:42" }, process: { pid: 42, startMs: 91 }, receiptSha256: "digest", url: "http://127.0.0.1:42/?plugin=generation3d", started: 100 };
  const rows = [{ id: "9-export-import-reload", ok: true, status: "pass", detail: { source: { ok: true }, export: { bytes: 42 }, reopen: { ok: true, geometry: { ok: true } }, reload: { persisted: true, geometry: { ok: true } } } }, { id: "page-errors", ok: true, status: "pass", detail: [] }];
  const valid = { expected: identity, actual: structuredClone(identity), rows, modified: 110, now: 120 };
  assert.equal(reactTransferEvidence(valid), true);
  assert.equal(reactTransferEvidence({ ...valid, modified: 99 }), false);
  assert.equal(reactTransferEvidence({ ...valid, modified: 121 }), false);
  for (const patch of [{ id: "old" }, { input: { ...identity.input, owner: "bob" } }, { input: { ...identity.input, logPath: "/old" } }, { input: { ...identity.input, cut: "old" } }, { lease: { ...identity.lease, pid: 43 } }, { process: { ...identity.process, startMs: 92 } }, { receiptSha256: "old" }, { url: "http://127.0.0.1:43/?plugin=generation3d" }]) assert.equal(reactTransferEvidence({ ...valid, actual: { ...identity, ...patch } }), false);
  for (const bad of [[], rows.slice(0, 1), [rows[0], { ...rows[1], detail: ["error"] }], [{ ...rows[0], detail: { ...rows[0].detail, reload: { persisted: false } } }, rows[1]], [...rows, { id: "watchdog", ok: false, status: "fail" }], [...rows, rows[0]]]) assert.equal(reactTransferEvidence({ ...valid, rows: bad }), false);
});

test("canonical child strips inherited substitutions, diagnostics and pins", () => {
  const parent = { PATH: "/bin", SEMIO_PROBE_MATH_DIR: "/old", SEMIO_PROBE_REQUESTER_CORE_SHA256: "old", SEMIO_PROBE_CAPTURE_TICK_ONLY: "1", SEMIO_PROBE_ONLY: "boot" };
  assert.deepEqual(probeEnvironment(parent, { SEMIO_PROBE_ONLY: "9" }, true), { PATH: "/bin", SEMIO_PROBE_ONLY: "9" });
  assert.equal(probeEnvironment(parent, {}, false).SEMIO_PROBE_MATH_DIR, "/old");
});
