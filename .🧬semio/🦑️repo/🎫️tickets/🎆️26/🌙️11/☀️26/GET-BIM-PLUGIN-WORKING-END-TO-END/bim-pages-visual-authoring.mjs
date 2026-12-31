import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { resolve } from "node:path";
import { verifyPagesPendingVisualV1, verifyPagesVisualVerdictV1 } from "./bim-pages-visual-verdict.mjs";

const encode = value => Buffer.from(JSON.stringify(value));

/** 📋 Prepares a pending checklist after validating the exact browser proof and screenshot inventory. */
export async function preparePagesVisualChecklistV1(args) {
  const pending = await verifyPagesPendingVisualV1(args);
  const root = await realpath(resolve(args.evidenceDir));
  return { ...pending, checks: pending.checks.map(row => ({...row, screenshotPath: resolve(root, ...row.screenshot.split("/")), result: "pending"})) };
}

/** ✅ Assembles a local verdict only from explicitly supplied, complete individual approvals. */
export async function assemblePagesVisualVerdictV1({ evidenceDir, candidateSha256, browserProofBytes, reviewer, approvals, signal }) {
  const checklist = await preparePagesVisualChecklistV1({ evidenceDir, candidateSha256, browserProofBytes, signal });
  assert.ok(Array.isArray(approvals), "Explicit approvals are required");
  const verdict = { schema: "semio.bim.pages-visual-verdict/v1", candidateSha256, browserProofSha256: checklist.browserProofSha256, visualManifestSha256: checklist.visualManifestSha256, reviewer, checks: approvals };
  await verifyPagesVisualVerdictV1({ evidenceDir, candidateSha256, browserProofBytes, verdictBytes: encode(verdict), signal });
  return verdict;
}
