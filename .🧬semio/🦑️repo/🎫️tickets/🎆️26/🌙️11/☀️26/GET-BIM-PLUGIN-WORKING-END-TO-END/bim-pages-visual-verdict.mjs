import { PNG_EVIDENCE_MAX_BYTES_V1, validatePngEvidenceV1 } from "./bim-png-evidence.mjs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, realpath } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { expectedGapChecksV1, pagesBrowserProofV1, pagesGapScenariosV1, validateGapReportV1 } from "./bim-acceptance-runner.mjs";

const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const digest = value => typeof value === "string" && /^[0-9a-f]{64}$/u.test(value);
const keys = (value, names) => value && typeof value === "object" && !Array.isArray(value)
  && Object.keys(value).sort().join("|") === names.slice().sort().join("|");

async function readEvidence(root, path, limit, signal) {
  signal?.throwIfAborted();
  const full = resolve(path);
  const rel = relative(root, full);
  assert.ok(rel && !isAbsolute(rel) && rel !== ".." && !rel.startsWith(".." + sep), "Evidence path escapes directory");
  const actual = await realpath(full);
  assert.equal(actual, full, "Evidence path contains a symlink");
  const before = await lstat(full);
  assert.ok(before.isFile() && before.size <= limit, "Invalid evidence file");
  const file = await open(full, constants.O_RDONLY | (constants.O_NOFOLLOW || 0));
  try {
    const stat = await file.stat();
    assert.ok(stat.isFile() && stat.dev === before.dev && stat.ino === before.ino && stat.size <= limit, "Evidence changed");
    const bytes = await file.readFile({ signal });
    const after = await file.stat();
    const current = await lstat(full);
    assert.ok(stat.dev === after.dev && stat.ino === after.ino && stat.size === bytes.length
      && stat.size === after.size && stat.mtimeMs === after.mtimeMs && stat.ctimeMs === after.ctimeMs
      && current.dev === stat.dev && current.ino === stat.ino && current.size === stat.size
      && current.mtimeMs === stat.mtimeMs && current.ctimeMs === stat.ctimeMs && await realpath(full) === full, "Evidence changed");
    signal?.throwIfAborted();
    return bytes;
  } finally { await file.close(); }
}

/** 📍 Checks the archived suite and verifies that the authored acceptance inputs still match it. */
export async function verifyPagesSuiteEvidenceV1(evidenceDir, suiteSha256, signal) {
  assert.ok(digest(suiteSha256), "Invalid browser acceptance suite digest");
  const root = resolve(evidenceDir);
  assert.equal(await realpath(root), root, "Evidence root contains a symlink");
  const bytes = await readEvidence(root, resolve(root, "pages-browser-suite.json"), 256 * 1024, signal);
  assert.equal(hash(bytes), suiteSha256, "Browser acceptance suite digest differs");
  const manifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  assert.ok(Array.isArray(manifest?.files), "Invalid browser acceptance suite inventory");
  const profile = manifest.files.some(row => row?.path === "bim-schedule-place-mounted.ts") ? "schedule-outline" : "standard";
  const { browserSuiteIdentityV1 } = await import("./bim-browser-suite.mjs");
  const current = await browserSuiteIdentityV1({ signal, profile });
  assert.equal(current.digest, suiteSha256, "Browser acceptance suite differs from the current authored suite");
  return profile;
}

/** 📋 Verifies the pinned browser proof and pending visual inventory without creating review decisions. */
export async function verifyPagesPendingVisualV1({ evidenceDir, candidateSha256, browserProofBytes, signal }) {
  signal?.throwIfAborted();
  assert.ok(digest(candidateSha256) && Buffer.isBuffer(browserProofBytes), "Invalid verifier input");
  const proof = JSON.parse(browserProofBytes.toString("utf8"));
  assert.ok(keys(proof, ["schema", "candidateSha256", "componentSha256", "sourceCut", "provenanceSha256", "releaseSha256", "visualManifestSha256", "suiteSha256", "scenarios"])
    && proof.schema === "semio.bim.pages-browser-proof/v1", "Invalid browser proof");
  pagesBrowserProofV1(proof);
  assert.equal(proof.candidateSha256, candidateSha256, "Candidate mismatch");
  const profile = await verifyPagesSuiteEvidenceV1(evidenceDir, proof.suiteSha256, signal);
  const root = resolve(evidenceDir);
  assert.equal(await realpath(root), root, "Evidence root contains a symlink");
  const manifestBytes = await readEvidence(root, resolve(root, "visual-review.json"), 4 * 1024 * 1024, signal);
  assert.equal(hash(manifestBytes), proof.visualManifestSha256, "Visual manifest mismatch");
  const manifest = JSON.parse(manifestBytes.toString("utf8"));
  assert.ok(keys(manifest, ["status", "checks", "reports"]) && manifest.status === "pending" && Array.isArray(manifest.checks)
    && manifest.checks.length > 0 && Array.isArray(manifest.reports), "Invalid visual inventory");
  const expectedScenarios = new Map(pagesGapScenariosV1.map(row => [row.name, row]));
  assert.equal(manifest.reports.length, expectedScenarios.size, "Incomplete gap report inventory");
  const expectedVisual = new Map();
  let origin;
  for (const row of manifest.reports) {
    assert.ok(keys(row, ["scenario", "sha256"]) && typeof row.scenario === "string" && digest(row.sha256), "Invalid gap report inventory");
    const scenario = expectedScenarios.get(row.scenario);
    assert.ok(scenario, "Duplicate or unexpected gap report");
    expectedScenarios.delete(row.scenario);
    const reportBytes = await readEvidence(root, resolve(root, scenario.name, "acceptance-gaps.json"), 4 * 1024 * 1024, signal);
    assert.equal(hash(reportBytes), row.sha256, "Gap report digest mismatch");
    const report = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(reportBytes));
    assert.ok(typeof report.url === "string" && new URL(report.url).origin === report.url && ["http:", "https:"].includes(new URL(report.url).protocol), "Invalid gap report origin");
    origin ??= report.url;
    validateGapReportV1(report, scenario.group, origin, await expectedGapChecksV1(scenario.group, scenario.checks, profile));
    for (const check of report.checks.filter(check => check.status === "look")) {
      assert.ok(typeof check.look === "string" && check.look.trim() && typeof check.screenshot === "string" && /^\d+-[a-z0-9-]+\.png$/u.test(check.screenshot), "Invalid gap visual reference");
      const key = check.group + "/" + check.check;
      assert.ok(!expectedVisual.has(key), "Duplicate gap visual reference");
      expectedVisual.set(key, { look: check.look, screenshot: scenario.name + "/" + check.screenshot });
    }
  }
  assert.equal(expectedScenarios.size, 0, "Incomplete gap report inventory");
  const identities = new Set(), paths = new Set();
  for (const row of manifest.checks) {
    signal?.throwIfAborted();
    assert.ok(keys(row, ["group", "check", "look", "screenshot", "sha256"])
      && typeof row.group === "string" && /^[a-z0-9-]+$/u.test(row.group)
      && typeof row.check === "string" && /^[a-z0-9-]+$/u.test(row.check)
      && typeof row.look === "string" && row.look.trim()
      && typeof row.screenshot === "string" && /^[a-z0-9-]+[/][0-9]+-[a-z0-9-]+[.]png$/u.test(row.screenshot) && digest(row.sha256), "Invalid visual inventory check");
    const key = row.group + "/" + row.check;
    assert.ok(!identities.has(key) && !paths.has(row.screenshot), "Duplicate visual inventory check");
    identities.add(key);
    paths.add(row.screenshot);
    const expected = expectedVisual.get(key);
    assert.ok(expected && expected.look === row.look && expected.screenshot === row.screenshot, "Visual inventory differs from gap reports");
    expectedVisual.delete(key);
    const bytes = await readEvidence(root, resolve(root, ...row.screenshot.split("/")), PNG_EVIDENCE_MAX_BYTES_V1, signal);
    assert.equal(hash(bytes), row.sha256, "Screenshot bytes mismatch");
    await validatePngEvidenceV1(bytes, signal);
  }
  assert.equal(expectedVisual.size, 0, "Gap reports have unreviewed visual checks");
  return { candidateSha256, browserProofSha256: hash(browserProofBytes), visualManifestSha256: proof.visualManifestSha256, checks: manifest.checks };
}

/** 🖼️ Verifies a local review against a complete browser proof and the exact pending screenshot inventory. */
export async function verifyPagesVisualVerdictV1({ evidenceDir, candidateSha256, browserProofBytes, verdictBytes, signal }) {
  assert.ok(Buffer.isBuffer(verdictBytes), "Invalid verifier input");
  const pending = await verifyPagesPendingVisualV1({ evidenceDir, candidateSha256, browserProofBytes, signal });
  const verdict = JSON.parse(verdictBytes.toString("utf8"));
  assert.ok(keys(verdict, ["schema", "candidateSha256", "browserProofSha256", "visualManifestSha256", "reviewer", "checks"])
    && verdict.schema === "semio.bim.pages-visual-verdict/v1"
    && typeof verdict.reviewer === "string" && verdict.reviewer.trim() === verdict.reviewer && verdict.reviewer.length > 0
    && Array.isArray(verdict.checks) && verdict.checks.length === pending.checks.length, "Invalid visual verdict");
  assert.equal(verdict.candidateSha256, candidateSha256, "Candidate mismatch");
  assert.equal(verdict.browserProofSha256, pending.browserProofSha256, "Browser proof mismatch");
  assert.equal(verdict.visualManifestSha256, pending.visualManifestSha256, "Visual manifest pin mismatch");
  const reviewed = new Map();
  for (const row of verdict.checks) {
    signal?.throwIfAborted();
    assert.ok(keys(row, ["group", "check", "screenshot", "sha256", "result"]) && row.result === "pass"
      && typeof row.group === "string" && /^[a-z0-9-]+$/u.test(row.group)
      && typeof row.check === "string" && /^[a-z0-9-]+$/u.test(row.check)
      && typeof row.screenshot === "string" && digest(row.sha256), "Invalid visual check verdict");
    const key = row.group + "/" + row.check;
    assert.ok(!reviewed.has(key), "Duplicate visual check");
    reviewed.set(key, row);
  }
  for (const row of pending.checks) {
    signal?.throwIfAborted();
    const key = row.group + "/" + row.check, review = reviewed.get(key);
    assert.ok(review && review.screenshot === row.screenshot && review.sha256 === row.sha256, "Visual check mismatch");
    reviewed.delete(key);
  }
  assert.equal(reviewed.size, 0, "Extra visual checks");
  return verdict;
}
