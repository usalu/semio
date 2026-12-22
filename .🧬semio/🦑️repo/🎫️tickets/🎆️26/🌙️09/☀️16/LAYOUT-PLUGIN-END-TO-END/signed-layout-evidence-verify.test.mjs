import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import test from "node:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { publishSignedLayoutEvidenceV1 } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/evidence.mjs";
import sharp from "sharp";
import * as evidenceVerifier from "./signed-layout-evidence-verify.mjs";
const { verifySignedEvidencePair } = evidenceVerifier;
import { signedPagedImageFixtureV1 } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/paged-fixture.mjs";
import law from "./signed-canvas-proof-law.json" with {type:"json"};

const sourceDigest = "0".repeat(64);
const activationSha256 = "1".repeat(64);
const privateHash = (digit) => ({ sha256: digit.repeat(64) });
const actor = { verifiedSurfaceId: privateHash("3"), activationGeneration: 4, instanceId: 7, appChannelVersion: 1, clientInstanceId: privateHash("4") };
const step = (name, detail) => ({ name, detail });
const scope = (digit) => digit.repeat(64);

async function fixture(commitWitness) {
  const png = await sharp({ create: { width: 9, height: 7, channels: 3, background: "red" } }).png().toBuffer();
  const common = { version: 1, sourceDigest, activationSha256, complete: true, canvasSha256: createHash("sha256").update(png).digest("hex") };
  const pageIdentity = { frameId: "private-frame", issuePage: "private-first-page", otherPage: "private-second-page" };
  const original = { ...common, kind: "original", scopeSha256: scope("5"), steps: [
    step("signed-original-painted", { ...pageIdentity, paint: { painted: true } }),
    step("signed-original-package", { sha256: scope("6"), sourceAddress: "blake3:" + scope("7"), frameId: pageIdentity.frameId, pageId: pageIdentity.issuePage, linkId: "private-original-link", loanRequestId: "1", uploadRequestId: "2", readRequestId: "3", bytes: 25_748, crossings: 9, uploadPages: 2, readPages: 2, readPasses: 1, readClosed: true }),
    step("signed-original-reopened", { ...pageIdentity, paint: { painted: true }, sha256: common.canvasSha256 }),
  ] };
  const pointer = { ...common, kind: "pointer", scopeSha256: scope("8"), steps: [
    step("document-socket", { surface: actor.verifiedSurfaceId }), step("rectangle-ready", actor), step("pan-ready", actor), step("pan-released", actor),
    step("created-page-drawing", {}), step("rectangle-after-export", actor), step("pointer-down", actor), step("pointer-move", actor),
    step("held-draft", { witness: { start: 5, end: 4 } }), step("pointer-up", actor), step("post-release-persisted-batch", {}), step("svg-one-addition", { before: 1, after: 2 }),
  ] };
  if (commitWitness) pointer.steps.splice(-1, 0, step("exact-committed-witness", commitWitness));
  const parent = mkdtempSync(fileURLToPath(new URL("./🗑️generated/signed-layout-verifier-", import.meta.url)));
  try {
    const scratch = join(parent, "scratch"), root = join(parent, "signed-layout");
    mkdirSync(scratch);
    writeFileSync(join(scratch, "canvas.png"), png);
    const publish = (kind, steps) => {
      writeFileSync(join(scratch, "report.json"), JSON.stringify({ complete: true, steps }));
      return publishSignedLayoutEvidenceV1({ root, scratch, kind, sourceDigest, activationSha256, spaceId: "private-space", documentId: kind });
    };
    return {
      original: publish("original", original.steps),
      pointer: publish("pointer", pointer.steps.map(({ name, detail }) => ({ name, ...detail }))),
      originalPng: png, pointerPng: png,
    };
  } finally { rmSync(parent, { recursive: true, force: true }); }
}

test("both retained reports bind the expected source, workflow and valid PNGs", async () => {
  const report = await verifySignedEvidencePair(await fixture(), sourceDigest, activationSha256);
  assert.equal(report.activationSha256, activationSha256);
  assert.deepEqual(report.original.canvas, { width: 9, height: 7 });
});

test("incomplete reports, mismatched actor and corrupt PNG evidence are rejected", async () => {
  const wrongActivation = await fixture();
  await assert.rejects(verifySignedEvidencePair(wrongActivation, sourceDigest, "9".repeat(64)));
  const incomplete = await fixture();
  incomplete.original.complete = false;
  await assert.rejects(verifySignedEvidencePair(incomplete, sourceDigest, activationSha256));
  const openLoan = await fixture();
  delete openLoan.original.steps[1].detail.detail.readClosed;
  await assert.rejects(verifySignedEvidencePair(openLoan, sourceDigest, activationSha256));
  const incompleteCrossings = await fixture();
  incompleteCrossings.original.steps[1].detail.detail.crossings = 3;
  await assert.rejects(verifySignedEvidencePair(incompleteCrossings, sourceDigest, activationSha256));
  const wrongPage = await fixture();
  wrongPage.original.steps[2].detail.detail.issuePage = privateHash("a");
  await assert.rejects(verifySignedEvidencePair(wrongPage, sourceDigest, activationSha256));
  const wrongRestartImage = await fixture();
  wrongRestartImage.original.steps[2].detail.detail.sha256 = scope("a");
  await assert.rejects(verifySignedEvidencePair(wrongRestartImage, sourceDigest, activationSha256));
  const crossActor = await fixture();
  crossActor.pointer.steps[9].detail = { ...actor, instanceId: 12 };
  await assert.rejects(verifySignedEvidencePair(crossActor, sourceDigest, activationSha256));
  const corrupt = await fixture();
  corrupt.originalPng = Buffer.from("changed");
  await assert.rejects(verifySignedEvidencePair(corrupt, sourceDigest, activationSha256));
});


async function sampledFixture() {
  const evidence = await fixture(), original = signedPagedImageFixtureV1();
  const source = Buffer.from(original.base64, "base64");
  const baseline = await sharp({create:{width:law.width,height:law.height,channels:4,background:{r:0,g:0,b:0,alpha:1}}}).png().toBuffer();
  const sampleBytes = {baseline,issuing:source,otherBefore:baseline,otherAfter:baseline};
  const parent = mkdtempSync(fileURLToPath(new URL("./🗑️generated/signed-layout-samples-", import.meta.url)));
  try {
    const scratch=join(parent,"scratch"),root=join(parent,"signed-layout");mkdirSync(scratch);
    writeFileSync(join(scratch,"report.json"),JSON.stringify({complete:true,canvasSamples:1,steps:[]}));
    writeFileSync(join(scratch,"canvas.png"),source);
    for(const [key,name] of Object.entries({baseline:"baseline",issuing:"issuing",otherBefore:"other-before",otherAfter:"other-after"}))writeFileSync(join(scratch,name+".png"),sampleBytes[key]);
    const published=publishSignedLayoutEvidenceV1({root,scratch,kind:"original",sourceDigest,activationSha256,spaceId:"private-space",documentId:"private-document"});
    evidence.original.canvasSamples=published.canvasSamples;evidence.original.canvasSha256=published.canvasSha256;evidence.originalPng=readFileSync(join(root,"original.png"));
    evidence.originalSamples=Object.fromEntries(Object.entries({baseline:"baseline",issuing:"issuing",otherBefore:"other-before",otherAfter:"other-after"}).map(([key,name])=>[key,readFileSync(join(root,"original-"+name+".png"))]));
    assert.ok(!readFileSync(join(root,"original.json"),"utf8").includes("private-document"));
    const step=name=>evidence.original.steps.find(row=>row.name===name).detail.detail;
    step("signed-original-painted").paint={painted:true,added:law.expectedAdded};
    step("signed-original-reopened").paint={painted:true,added:law.expectedAdded};step("signed-original-reopened").sha256=published.canvasSha256;
    Object.assign(step("signed-original-package"),{bytes:source.length,crossings:Math.ceil(source.length/4096)+2,sha256:createHash("sha256").update(source).digest("hex"),sourceAddress:original.address});
    return evidence;
  } finally { rmSync(parent,{recursive:true,force:true}); }
}

test("independent source-color samples prove both page ownership and restored paint",async()=>{
 const evidence=await sampledFixture();
 const result=await verifySignedEvidencePair(evidence,sourceDigest,activationSha256,{requireOriginalSamples:true});
 assert.equal(result.original.canvasProof,"sampled-source-colors-v1");
 const older=await fixture();await assert.rejects(verifySignedEvidencePair(older,sourceDigest,activationSha256,{requireOriginalSamples:true}));
 const corrupt=await sampledFixture();corrupt.originalSamples.issuing=Buffer.from("changed");await assert.rejects(verifySignedEvidencePair(corrupt,sourceDigest,activationSha256,{requireOriginalSamples:true}));
 const wrong=await sampledFixture();wrong.originalSamples.otherAfter=wrong.originalSamples.issuing;wrong.original.canvasSamples.otherAfter=createHash("sha256").update(wrong.originalSamples.otherAfter).digest("hex");await assert.rejects(verifySignedEvidencePair(wrong,sourceDigest,activationSha256,{requireOriginalSamples:true}));
 const missing=await sampledFixture();delete missing.originalSamples.baseline;await assert.rejects(verifySignedEvidencePair(missing,sourceDigest,activationSha256,{requireOriginalSamples:true}));
 const issue=await sampledFixture();issue.originalSamples.issuing=issue.originalSamples.baseline;issue.original.canvasSamples.issuing=createHash("sha256").update(issue.originalSamples.issuing).digest("hex");await assert.rejects(verifySignedEvidencePair(issue,sourceDigest,activationSha256,{requireOriginalSamples:true}));
 const restored=await sampledFixture();restored.originalPng=restored.originalSamples.baseline;restored.original.canvasSha256=createHash("sha256").update(restored.originalPng).digest("hex");restored.original.steps.find(row=>row.name==="signed-original-reopened").detail.detail.sha256=restored.original.canvasSha256;await assert.rejects(verifySignedEvidencePair(restored,sourceDigest,activationSha256,{requireOriginalSamples:true}));
});

test("sampled Original reports prove their own phase without a pointer report", async () => {
  for (const { input, accept } of law.originalCases) {
    const { original, originalPng, originalSamples } = input === "missing-samples" ? await fixture() : await sampledFixture();
    if (input === "incomplete") original.complete = false;
    const receipt = original.steps.find(row => row.name === "signed-original-package").detail.detail;
    if (input === "foreign-package-page") receipt.pageId = privateHash("a");
    if (input === "foreign-package-frame") receipt.frameId = privateHash("b");
    if (input === "missing-read-identity") delete receipt.readRequestId;
    if (input === "too-many-read-passes") receipt.readPasses = 3;
    if (input === "missing-delivered-read-pages") receipt.readPages = 0;
    const expectedSource = input === "foreign-cut" ? "a".repeat(64) : sourceDigest;
    const activation = input === "foreign-activation" ? "b".repeat(64) : activationSha256;
    const confirmation = evidenceVerifier.verifySignedOriginalEvidence({ original, originalPng, originalSamples }, expectedSource, activation);
    if (!accept) {
      await assert.rejects(confirmation, input);
      continue;
    }
    const result = await confirmation;
    assert.equal(result.sourceDigest, sourceDigest);
    assert.equal(result.activationSha256, activationSha256);
    assert.equal(result.original.canvasProof, "sampled-source-colors-v1");
    assert.deepEqual(result.original.canvas, { width: law.width, height: law.height });
    assert.equal(Object.hasOwn(result, "pointer"), false);
  }
});

test("CLI completes Original with only its published files and rejects pointer mode", async () => {
  const parent = mkdtempSync(fileURLToPath(new URL("./🗑️generated/signed-layout-original-cli-", import.meta.url)));
  try {
    const { original, originalPng, originalSamples } = await sampledFixture();
    const activationReceipt = { schema: "semio.dev.activation/v1", variant: "layout", profile: "release" };
    const activationBytes = JSON.stringify(activationReceipt);
    original.activationSha256 = createHash("sha256").update(activationBytes).digest("hex");
    const activationFile = join(parent, "activation.json");
    writeFileSync(activationFile, activationBytes);
    writeFileSync(join(parent, "original.json"), JSON.stringify(original));
    writeFileSync(join(parent, "original.png"), originalPng);
    for (const [field, name] of Object.entries({ baseline: "baseline", issuing: "issuing", otherBefore: "other-before", otherAfter: "other-after" })) {
      writeFileSync(join(parent, "original-" + name + ".png"), originalSamples[field]);
    }
    const verifier = fileURLToPath(new URL("./signed-layout-evidence-verify.mjs", import.meta.url));
    const args = [verifier, parent, sourceDigest, activationFile];
    const invoke = (...flags) => spawnSync(process.execPath, [...args, ...flags], { encoding: "utf8", timeout: 10_000 });
    const scoped = invoke("--original-only");
    assert.equal(scoped.status, 0, scoped.stderr);
    const report = JSON.parse(scoped.stdout);
    assert.deepEqual(report.original.canvas, { width: law.width, height: law.height });
    assert.equal(Object.hasOwn(report, "pointer"), false);
    assert.match(invoke().stderr, /pointer\.json/);
    assert.match(invoke("--original-only", "--require-commit-witness").stderr, /Usage/);
  } finally { rmSync(parent, { recursive: true, force: true }); }
});

test("strict pointer evidence must survive retention after persistence and before export", async () => {
  const options = { requireCommitWitness: true };
  const expected = { sha256: createHash("sha256").update("independent committed subset").digest("hex"), count: 2 };
  const ordinary = await fixture();
  await assert.rejects(verifySignedEvidencePair(ordinary, sourceDigest, activationSha256, options), /exact-committed-witness/);
  await assert.rejects(fixture({ ...expected, actor: "private actor" }), /Exact committed pointer witness required/);
  const strict = await fixture(expected);
  const step = strict.pointer.steps.find(row => row.name === "exact-committed-witness");
  assert.deepEqual(step.detail, expected);
  const verified = await verifySignedEvidencePair(strict, sourceDigest, activationSha256, options);
  assert.deepEqual(verified.pointer.commitWitness, expected);

  const invalid = structuredClone(strict);
  invalid.pointer.steps.find(row => row.name === step.name).detail.count = 0;
  await assert.rejects(verifySignedEvidencePair(invalid, sourceDigest, activationSha256, options));
  const unsupported = structuredClone(strict);
  unsupported.pointer.steps.find(row => row.name === step.name).detail.sha256 = "arbitrary identity";
  await assert.rejects(verifySignedEvidencePair(unsupported, sourceDigest, activationSha256, options));
  const misplaced = structuredClone(strict);
  const last = misplaced.pointer.steps.pop();
  misplaced.pointer.steps.splice(-1, 0, last);
  await assert.rejects(verifySignedEvidencePair(misplaced, sourceDigest, activationSha256, options), /out-of-order/);
  const crossScope = structuredClone(strict);
  crossScope.original.steps.push(step);
  await assert.rejects(verifySignedEvidencePair(crossScope, sourceDigest, activationSha256, options));
});

test("strict original export checks reject missing, mismatched and invalid witnesses", async () => {
 const base = await fixture();
 const painted = base.original.steps[0].detail.detail;
 const common = {frameId: painted.frameId, valid:true, sha256:"a".repeat(64)};
 const colors = [{expected:4,matched:4},{expected:8,matched:6}];
 const rows = [step("signed-original-svg",{detail:{...common,bytes:100,width:10,height:20}}),step("signed-original-png",{detail:{...common,width:10,height:20,colors}}),step("signed-original-pdf",{detail:{...common,width:10,height:20,colors,pages:2}})];
 const opts={requireOriginalExports:true};
 await assert.rejects(verifySignedEvidencePair(base,sourceDigest,activationSha256,opts));
 base.original.steps.splice(1,0,...rows);
 await verifySignedEvidencePair(base,sourceDigest,activationSha256,opts);
 for(const mutate of [x=>x.original.steps[2].detail.detail.frameId=privateHash("f"),x=>x.original.steps[3].detail.detail.pages=0,x=>x.original.steps[2].detail.detail.colors[0].matched=0,x=>x.original.steps[1].detail.detail.sha256="bad"]){const x=structuredClone(base);mutate(x);await assert.rejects(verifySignedEvidencePair(x,sourceDigest,activationSha256,opts));}
});
