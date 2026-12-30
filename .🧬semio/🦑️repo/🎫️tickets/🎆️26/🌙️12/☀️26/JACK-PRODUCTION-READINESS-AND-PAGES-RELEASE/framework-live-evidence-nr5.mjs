import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile } from "node:fs/promises";
import { join, relative } from "node:path";

const framework = "🧰️framework/Cargo.lock", rootLock = "Cargo.lock";
const frameworkDigest = "951e892c9e260172d5a6d5439905c8ed598652a7aea70f29369857bfc61c4501";
const evidenceDigest = "9c58f5a11ea57a6109338c78490641dc63aed032e6bc19f14a8f54fe7f043669";
const runId = "20261229T193504655Z-96918-jrhw2g";
const sha = bytes => createHash("sha256").update(bytes).digest("hex");

/** 📋️ Validates evidence for the lock actually in use by the native tests. */
export function requireFrameworkLiveEvidence(receipt, locks) {
  assert.deepEqual(Object.keys(receipt).sort(), [
    "checker", "checkers", "findings", "frameworkLock", "inputs", "members", "rootLock", "schema", "scope",
  ]);
  assert.equal(receipt.schema, "semio.jack.framework-live-lock-check/v1");
  assert.equal(receipt.checker, "lockCheckV1");
  assert.equal(receipt.scope, "complete-framework-workspace");
  assert.equal(receipt.findings, 0);
  assert.equal(receipt.frameworkLock, locks[framework]);
  assert.equal(receipt.rootLock, locks[rootLock]);
  for (const field of ["members", "inputs", "checkers"]) assert(Array.isArray(receipt[field]) && receipt[field].length > 0, field);
}

/** 🪪 Pins the successful checker record and rechecks every checked manifest. */
export async function verifyFrameworkLiveEvidence(root, ticket, locks) {
  const script = relative(root, join(ticket, "framework-live-lock-nr5.ts"));
  const path = join(ticket, "🗑️generated", "framework-live-lock-checked-951e892c9e26-nr5.json");
  const prefix = "repo tools exec --light bun -- ./" + script + " --lock=" + frameworkDigest;
  const run = JSON.parse(await readFile(join(root, ".cache", "f", "runs", runId, "run.json")));
  assert.equal(run.id, runId);
  assert.equal(run.command, new TextDecoder().decode(Buffer.from(prefix).subarray(0,200), { stream: true }));
  assert.equal(run.state, "finished");
  assert.equal(run.exitCode, 0);
  const bytes = await readFile(path);
  assert.equal(sha(bytes), evidenceDigest);
  const receipt = JSON.parse(bytes);
  requireFrameworkLiveEvidence(receipt, locks);
  assert.equal(receipt.members.length, 603);
  assert.equal(receipt.inputs.length, 2031);
  assert.equal(receipt.checkers.length, 5);
  for (const pin of receipt.inputs.concat(receipt.checkers, [
    { path: framework, sha256: receipt.frameworkLock },
    { path: rootLock, sha256: receipt.rootLock },
  ])) {
    const file = join(root, pin.path);
    assert((await lstat(file)).isFile(), pin.path);
    assert.equal(sha(await readFile(file)), pin.sha256, pin.path);
  }
  return { runId, receiptSha256: evidenceDigest };
}

/** 📜️ Binds a completed native transcript to exactly one verified live-lock receipt. */
export function requireFrameworkNativeEvidenceRecord(log, evidence) {
  const lines = log.split("\n").filter(line=>line.startsWith('{"stage":"nr","liveEvidence":'));
  assert.equal(lines.length, 1, "Expected one checked-live framework receipt");
  assert.deepEqual(JSON.parse(lines[0]), { stage: "nr", liveEvidence: evidence });
}
