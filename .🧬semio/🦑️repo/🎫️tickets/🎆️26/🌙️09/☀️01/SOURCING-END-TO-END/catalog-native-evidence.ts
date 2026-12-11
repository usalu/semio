import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./catalog-native-evidence.schema.json" with { type: "json" };
import { validateVerdicts } from "./functional-artifact-binding.ts";

const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

/** 🪪️ Admits a completed owned bilingual History report and its retained source identity. */
export function admitNativeHistoryV1(receipt: any, readyBytes: Uint8Array, historyBytes: Uint8Array, ownerPid: number, ownerResult: any) {
  assert.equal(validateJsonSchemaSubset(schema, receipt).length, 0, "Closed History completion receipt required");
  assert.equal(receipt.launcher, ownerPid);
  assert.ok(ownerResult?.result === 0 && ownerResult?.acceptance?.kind === "exited" && ownerResult.acceptance.code === 0, "Completed managed acceptance required");
  assert.equal(receipt.readySha256, hash(readyBytes));
  assert.equal(receipt.historySha256, hash(historyBytes));
  const ready = JSON.parse(Buffer.from(readyBytes).toString("utf8"));
  assert.equal(ready.sourceCutDigest, receipt.sourceCutDigest);
  const rows = JSON.parse(Buffer.from(historyBytes).toString("utf8"));
  validateVerdicts(rows, "history");
  return { cut: receipt.sourceCutDigest as string, rows };
}
