import assert from "node:assert/strict";
import { constants } from "node:fs";
import { copyFile, readFile, rename, rm } from "node:fs/promises";
import { createHash } from "node:crypto";
import { basename, join } from "node:path";
import { decodeCargoProvenanceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { componentFileSha256 } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/exact-component-input.mjs";

export function numberedWfcStageRevision(stageName: string): string | undefined {
  return /^wfc-browser-(r[1-9]\d*)$/u.exec(stageName)?.[1];
}

export function assertWfcMaterializedComponent(componentSha256: unknown, receiptSha256: string): void {
  assert.equal(componentSha256, receiptSha256, "The materialized component must match the verified native receipt");
}

/** 🔐️ Verifies the retained component against its successful native build receipt. */
export async function verifyWfcComponentReceipt(generated: string, revision: string, retain = false) {
  assert.match(revision, /^r[1-9]\d*$/u);
  const capturePath = join(generated, `wfc-component-current-${revision}.json`);
  const receiptPath = capturePath + ".receipt.json";
  const capture = await Bun.file(capturePath).json();
  assert.equal(capture.schema, "semio.cargo.capture/v1");
  assert.deepEqual(capture.exit, { capacity: "none", signal: null, status: 0 });
  assert.equal(capture.receipt.path, receiptPath);
  const bytes = await readFile(receiptPath);
  const receiptSha256 = createHash("sha256").update(bytes).digest("hex");
  assert.equal(receiptSha256, capture.receipt.sha256);
  const receipt = decodeCargoProvenanceV1(bytes.toString("utf8"));
  assert.equal(receipt.status, 0);
  assert.equal(receipt.cancelled, false);
  const unit = receipt.units.find(row => row.message.target?.name === "semio_hub_wfc_component" && row.artifacts.some(file => basename(file.path) === "semio_hub_wfc_component.wasm"));
  assert.ok(unit, "The receipt contains the composed WFC Wasm unit");
  const artifact = unit.artifacts.find(file => basename(file.path) === "semio_hub_wfc_component.wasm");
  assert.ok(artifact?.sha256 && /[/\\]wasm32-wasip2[/\\]/u.test(artifact.path));
  const retained = join(generated, `wfc-component-current-${revision}.wasm`);
  if (retain && !(await Bun.file(retained).exists())) {
    const snapshot = retained + "." + process.pid + ".tmp";
    try {
      await copyFile(artifact.path, snapshot, constants.COPYFILE_FICLONE | constants.COPYFILE_EXCL);
      assert.equal(await componentFileSha256(snapshot), artifact.sha256);
      await rename(snapshot, retained);
    } finally { await rm(snapshot, { force: true }); }
  }
  assert.equal(await componentFileSha256(retained), artifact.sha256);
  assert.deepEqual([...new Uint8Array(await Bun.file(retained).slice(0, 8).arrayBuffer())], [0, 97, 115, 109, 13, 0, 1, 0]);
  return { receipt, receiptSha256, artifact, retained };
}
