import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { releaseRunId } from "./release-run-cut";

export const r2Pins = Object.freeze({ stageSha256: "f95fc60259c2e03e8df74540dd57162b85cfa99b5e1a72ef39e02903e529419b", inventorySha256: "e4cb0c39ba444cbf2205e0346008afcb9234ad60a0ca4094233a5d0cbab65045" });
export const managedR2SourcePins = Object.freeze({ stage:"nz7", manifest:"31a6318b8d094e22126537fcc587a6281b240d3ff9f15d80efaa94691443435d", inventory:"112f53dc10c8c791c0574b0f74c847d6770f9604cd06bec8e028521c05b5c15e" });
export type R2Preparation = Readonly<{ schema: "semio.jack.r2-preparation/v1"; oldRun: string; selectedRun: string; branch: "adopt" | "replace"; stageSha256: string; inventorySha256: string; records: Readonly<{ old: Readonly<{ recordSha256: string; logSha256: string }>; selected: Readonly<{ recordSha256: string; logSha256: string }> }> }>;
const prefix = "[jack-managed-r2-source] ";

export function managedR2SourceCutLine(receipt: R2Preparation): string {
  assert.equal(receipt.schema, "semio.jack.r2-preparation/v1");
  assert.match(receipt.oldRun, releaseRunId);
  assert.match(receipt.selectedRun, releaseRunId);
  assert(receipt.branch === "adopt" || receipt.branch === "replace");
  assert.equal(receipt.oldRun === receipt.selectedRun, receipt.branch === "adopt");
  assert.equal(receipt.stageSha256, r2Pins.stageSha256);
  assert.equal(receipt.inventorySha256, r2Pins.inventorySha256);
  for (const pair of [receipt.records.old, receipt.records.selected]) for (const digest of [pair.recordSha256, pair.logSha256]) assert.match(digest, /^[a-f0-9]{64}$/u);
  const receiptSha256 = createHash("sha256").update(JSON.stringify(receipt)).digest("hex");
  return prefix + JSON.stringify({ ...managedR2SourcePins, preparationRun: receipt.selectedRun, oldPreparationRun: receipt.oldRun, preparationBranch: receipt.branch, ...r2Pins, receiptSha256 });
}

export function requireManagedR2SourceCut(log: string, receipt: R2Preparation): string {
  assert.deepEqual(log.split(/\r?\n/u).filter((line) => line.startsWith(prefix)), [managedR2SourceCutLine(receipt)]);
  return receipt.selectedRun;
}
