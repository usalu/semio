import { expect, test } from "bun:test";
import { requireFrameworkLiveEvidence, requireFrameworkNativeEvidenceRecord } from "./framework-live-evidence.mjs";

const framework = "🧰️framework/Cargo.lock";
const rootLock = "Cargo.lock";
const a = "a".repeat(64), b = "b".repeat(64);
const locks = { [framework]: a, [rootLock]: b };
const base = {
  schema: "semio.jack.framework-live-lock-check/v1",
  checker: "lockCheckV1",
  scope: "complete-framework-workspace",
  frameworkLock: a,
  rootLock: b,
  members: ["🧰️framework/example/Cargo.toml"],
  inputs: [{ path: "🧰️framework/Cargo.toml", sha256: a }],
  checkers: [{ path: "check.ts", sha256: b }],
  findings: 0,
};

test("current framework evidence binds both locks and a complete successful checker", () => {
  expect(() => requireFrameworkLiveEvidence(base, locks)).not.toThrow();
  for (const receipt of [
    { ...base, landed: true },
    { ...base, findings: 1 },
    { ...base, inputs: [] },
    { ...base, checkers: [] },
    { ...base, members: [] },
    { ...base, scope: "partial" },
    { ...base, rootLock: a },
    { ...base, frameworkLock: b },
  ]) expect(() => requireFrameworkLiveEvidence(receipt, locks)).toThrow();
});

test("native completion must name the exact checked-live evidence once", () => {
  const evidence = { runId: "20261229T170223488Z-86499-qps3b1", receiptSha256: "0fc34fc859754b4add95cad468a19103caa39a09181d9b47f9abc16de1f74d72" };
  const line = JSON.stringify({ stage: "nr", liveEvidence: evidence });
  expect(() => requireFrameworkNativeEvidenceRecord(line, evidence)).not.toThrow();
  for (const log of [
    "",
    line+"\n"+line,
    JSON.stringify({ stage: "nr", liveEvidence: { ...evidence, runId: "earlier" } }),
    JSON.stringify({ stage: "nr", liveEvidence: { ...evidence, receiptSha256: a } }),
  ]) expect(() => requireFrameworkNativeEvidenceRecord(log, evidence)).toThrow();
});
