import assert from "node:assert/strict";

/** 🧾 Binds the painted archive file to one successful execution of the selected native test. */
export function verifyPaintedProducer(receipt, output, archiveModifiedAtMs) {
  assert.equal(receipt.exitCode, 0, "Painted archive producer failed");
  const log = output.replace(/\x1b\[[0-9;]*m/g, "");
  assert.match(log, /^test archive::painted_archive::produce_painted_viewer_archive \.\.\. ok\r?$/m, "Expected the exact painted archive test to pass");
  assert.match(log, /^test result: ok\. 1 passed; 0 failed;/m, "Expected one successful native test");
  const { startedAtMs, finishedAtMs } = receipt;
  assert.ok(Number.isFinite(startedAtMs) && Number.isFinite(finishedAtMs) && Number.isFinite(archiveModifiedAtMs)
    && archiveModifiedAtMs >= startedAtMs && archiveModifiedAtMs <= finishedAtMs, "Painted archive falls outside the producer run");
}
