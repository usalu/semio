import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstatSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import sharp from "sharp";
import { signedPagedImageFixtureV1 } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/paged-fixture.mjs";
import { pickedOriginalCanvasPaint } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/media.mjs";

const schema = JSON.parse(readFileSync("🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/evidence.schema.json", "utf8"));
const validate = new Ajv().compile(schema);
const hex = /^[0-9a-f]{64}$/u;
const sourceAddress = /^blake3:[0-9a-f]{64}$/u;
const actorFields = ["verifiedSurfaceId", "activationGeneration", "instanceId", "appChannelVersion", "clientInstanceId"];
const actorSteps = ["rectangle-ready", "pan-ready", "pan-released", "rectangle-after-export", "pointer-down", "pointer-move", "pointer-up"];

function stepsInOrder(report, required) {
  const steps = new Map(report.steps.map(({ name, detail }, index) => [name, { detail, index }]));
  assert.equal(steps.size, report.steps.length);
  let index = -1;
  for (const name of required) {
    const step = steps.get(name);
    assert.ok(step?.detail && step.index > index, "Missing or out-of-order signed evidence step " + name);
    index = step.index;
  }
  return (name) => steps.get(name).detail;
}

async function verifiedCanvas(bytes, expected) {
  assert.ok(Buffer.isBuffer(bytes) && bytes.length <= 8_388_608);
  assert.match(expected, hex);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), expected);
  const image = sharp(bytes, { limitInputPixels: 16_777_216, failOn: "error" });
  const { format, width, height } = await image.metadata();
  assert.ok(format === "png" && width > 0 && height > 0);
  await image.stats();
  return { width, height };
}

function verifiedReport(report, kind, expectedSource, expectedActivation) {
  assert.match(expectedSource, hex);
  assert.match(expectedActivation, hex);
  assert.ok(validate(report), "Invalid retained " + kind + " report");
  assert.equal(report.kind, kind);
  assert.equal(report.sourceDigest, expectedSource);
  assert.equal(report.activationSha256, expectedActivation);
  assert.equal(report.complete, true);
}

export async function verifySignedOriginalEvidence({ original, originalPng, originalSamples }, expectedSource, expectedActivation, { requireOriginalSamples = true, requireOriginalExports = false } = {}) {
  verifiedReport(original, "original", expectedSource, expectedActivation);
  const originalStep = stepsInOrder(original, ["signed-original-painted", "signed-original-package", "signed-original-reopened"]);
  if (requireOriginalExports) {
    const exports = stepsInOrder(original, ["signed-original-painted", "signed-original-svg", "signed-original-png", "signed-original-pdf", "signed-original-package"]);
    const frame = exports("signed-original-painted").detail.frameId;
    for (const name of ["signed-original-svg", "signed-original-png", "signed-original-pdf"]) {
      const value = exports(name).detail;
      assert.deepEqual(value.frameId, frame);
      assert.equal(value.valid, true);
      assert.match(value.sha256, hex);
      assert.ok(Number.isSafeInteger(value.width) && value.width > 0 && Number.isSafeInteger(value.height) && value.height > 0);
      if (name === "signed-original-svg") assert.ok(Number.isSafeInteger(value.bytes) && value.bytes > 32);
      else {
        assert.deepEqual([value.width, value.height], [exports("signed-original-png").detail.width, exports("signed-original-png").detail.height]);
        assert.ok(Array.isArray(value.colors) && value.colors.length === 2);
        for (const color of value.colors) assert.ok(Number.isSafeInteger(color.expected) && color.expected >= 4 && Number.isSafeInteger(color.matched) && color.matched <= color.expected && color.matched >= color.expected * 0.75);
        if (name === "signed-original-pdf") assert.ok(Number.isSafeInteger(value.pages) && value.pages > 0);
      }
    }
  }
  const painted = originalStep("signed-original-painted").detail;
  const reopened = originalStep("signed-original-reopened").detail;
  assert.equal(painted.paint?.painted, true);
  assert.equal(reopened.paint?.painted, true);
  for (const field of ["frameId", "issuePage", "otherPage"]) {
    assert.match(painted[field]?.sha256 ?? "", hex);
    assert.deepEqual(reopened[field], painted[field]);
  }
  assert.notDeepEqual(reopened.issuePage, reopened.otherPage);
  assert.equal(reopened.sha256, original.canvasSha256);
  const pkg = originalStep("signed-original-package").detail;
  assert.deepEqual(pkg.frameId, painted.frameId, "Package references a different picked frame");
  assert.deepEqual(pkg.pageId, painted.issuePage, "Package references a different issuing page");
  for (const field of ["linkId", "loanRequestId", "uploadRequestId", "readRequestId"]) assert.match(pkg[field]?.sha256 ?? "", hex);
  assert.match(pkg.sha256, hex);
  assert.match(pkg.sourceAddress, sourceAddress);
  assert.ok(Number.isSafeInteger(pkg.bytes) && pkg.bytes > 0);
  assert.equal(pkg.crossings, Math.ceil(pkg.bytes / 4_096) + 2);
  assert.equal(pkg.readClosed, true);
  assert.ok(Number.isSafeInteger(pkg.uploadPages) && pkg.uploadPages > 0 && pkg.uploadPages <= pkg.bytes);
  assert.ok(pkg.readPasses === 1 || pkg.readPasses === 2, "Original read did not complete an admitted pass");
  assert.ok(Number.isSafeInteger(pkg.readPages) && pkg.readPages >= pkg.readPasses && pkg.readPages / 2 <= pkg.bytes, "Invalid delivered Original read page count");

  if (requireOriginalSamples) assert.ok(original.canvasSamples, "Required original canvas samples missing");
  if (original.canvasSamples) {
    assert.ok(originalSamples && typeof originalSamples === "object", "Original canvas sample bytes required");
    const sampleNames = ["baseline", "issuing", "otherBefore", "otherAfter"];
    for (const name of sampleNames) await verifiedCanvas(originalSamples[name], original.canvasSamples[name]);
    const fixture = signedPagedImageFixtureV1(), source = Buffer.from(fixture.base64, "base64");
    assert.equal(pkg.bytes, source.length);
    assert.equal(pkg.sha256, createHash("sha256").update(source).digest("hex"));
    assert.equal(pkg.sourceAddress, fixture.address);
    const issuing = await pickedOriginalCanvasPaint(originalSamples.baseline, originalSamples.issuing, source);
    const other = await pickedOriginalCanvasPaint(originalSamples.otherBefore, originalSamples.otherAfter, source);
    const restored = await pickedOriginalCanvasPaint(originalSamples.baseline, originalPng, source);
    assert.equal(issuing.painted, true, "Issuing page did not paint both source colors");
    assert.ok(other.added.every(count => count < 4), "Other page gained a source color");
    assert.equal(restored.painted, true, "Reopened page did not paint both source colors");
    assert.deepEqual(issuing.added, painted.paint.added);
    assert.deepEqual(restored.added, reopened.paint.added);
  }

  const canvas = await verifiedCanvas(originalPng, original.canvasSha256);
  return { sourceDigest: expectedSource, activationSha256: expectedActivation, original: { scopeSha256: original.scopeSha256, sourceAddress: pkg.sourceAddress, canvas, canvasProof: original.canvasSamples ? "sampled-source-colors-v1" : "producer-only" } };
}

export async function verifySignedEvidencePair({ original, pointer, originalPng, pointerPng, originalSamples }, expectedSource, expectedActivation, { requireOriginalSamples = false, requireCommitWitness = false, requireOriginalExports = false } = {}) {
  verifiedReport(pointer, "pointer", expectedSource, expectedActivation);
  assert.equal(pointer.canvasSamples, undefined);
  const hasCommitWitness = pointer.steps.some(step => step.name === "exact-committed-witness");
  const p = stepsInOrder(pointer, ["document-socket", "rectangle-ready", "pan-ready", "pan-released", "created-page-drawing", "rectangle-after-export", "pointer-down", "pointer-move", "held-draft", "pointer-up", "post-release-persisted-batch", ...(requireCommitWitness || hasCommitWitness ? ["exact-committed-witness"] : []), "svg-one-addition"]);
  const commitWitness = hasCommitWitness ? p("exact-committed-witness") : undefined;
  const actor = p("rectangle-ready");
  for (const field of actorFields) {
    assert.ok(actor[field] !== undefined);
    for (const name of actorSteps) assert.deepEqual(p(name)[field], actor[field], "Mismatched signed actor field " + field);
  }
  assert.deepEqual(p("document-socket").surface, actor.verifiedSurfaceId);
  const { start, end } = p("held-draft").witness ?? {};
  assert.ok(start >= 4 && end >= 4);
  const { before, after } = p("svg-one-addition");
  assert.ok(Number.isSafeInteger(before) && after === before + 1);
  const [originalEvidence, pointerCanvas] = await Promise.all([
    verifySignedOriginalEvidence({ original, originalPng, originalSamples }, expectedSource, expectedActivation, { requireOriginalSamples, requireOriginalExports }),
    verifiedCanvas(pointerPng, pointer.canvasSha256),
  ]);
  return { ...originalEvidence, pointer: { scopeSha256: pointer.scopeSha256, canvas: pointerCanvas, ...(commitWitness ? { commitWitness } : {}) } };
}

function bounded(root, name, maximum) {
  const path = join(root, name);
  const stat = lstatSync(path);
  assert.ok(stat.isFile() && stat.size <= maximum);
  return readFileSync(path);
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const flags = new Set(process.argv.slice(5));
  const originalOnly = flags.has("--original-only");
  const requireCommitWitness = flags.has("--require-commit-witness");
  const requireOriginalSamples = flags.has("--require-original-samples");
  const requireOriginalExports = flags.has("--require-original-exports");
  const allowedFlags = new Set(["--original-only", "--require-original-samples", "--require-commit-witness", "--require-original-exports"]);
  if (process.argv.length < 5 || flags.size !== process.argv.length - 5 || [...flags].some(flag => !allowedFlags.has(flag)) || (originalOnly && requireCommitWitness)) throw Error("Usage: signed-layout-evidence-verify.mjs <owned evidence directory> <expected source digest> <owner activation receipt> [--original-only | --require-commit-witness] [--require-original-samples] [--require-original-exports]");
  const root = process.argv[2];
  const activationPath = process.argv[4];
  const activation = JSON.parse(bounded(dirname(activationPath), basename(activationPath), 262_144));
  assert.equal(activation.schema, "semio.dev.activation/v1");
  assert.equal(activation.variant, "layout");
  assert.equal(activation.profile, "release");
  const activationDigest = createHash("sha256").update(JSON.stringify(activation)).digest("hex");
  const evidence = {
    original: JSON.parse(bounded(root, "original.json", 262_144)),
    originalPng: bounded(root, "original.png", 8_388_608),
  };
  if (evidence.original.canvasSamples) evidence.originalSamples = {
    baseline: bounded(root, "original-baseline.png", 8_388_608), issuing: bounded(root, "original-issuing.png", 8_388_608),
    otherBefore: bounded(root, "original-other-before.png", 8_388_608), otherAfter: bounded(root, "original-other-after.png", 8_388_608),
  };
  if (!originalOnly) {
    evidence.pointer = JSON.parse(bounded(root, "pointer.json", 262_144));
    evidence.pointerPng = bounded(root, "pointer.png", 8_388_608);
  }
  const verified = originalOnly
    ? await verifySignedOriginalEvidence(evidence, process.argv[3], activationDigest, { requireOriginalSamples: true, requireOriginalExports })
    : await verifySignedEvidencePair(evidence, process.argv[3], activationDigest, { requireOriginalSamples, requireCommitWitness, requireOriginalExports });
  console.log(JSON.stringify(verified, null, 2));
}
