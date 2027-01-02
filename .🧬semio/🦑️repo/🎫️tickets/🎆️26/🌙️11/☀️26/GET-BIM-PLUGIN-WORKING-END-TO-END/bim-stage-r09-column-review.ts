import { applyPatch, parsePatch } from "diff";
import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import Ajv from "ajv";
import { successorSourceLayers } from "./bim-release-successor.ts";

const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const folder = import.meta.dirname;
const generated = join(folder, "🗑️generated");
const stage = join(generated, "bim-ifc-column-frame-stage");
const baselinePin = "66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a";
const frozenPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const pins = process.argv.slice(2);
const digest = /^[0-9a-f]{64}$/;
assert.ok(pins.length > 0 && pins.length <= 15 && pins.every(pin => digest.test(pin)),
  "Provide the IFC column frame pin followed by the exact type profile, mapped body, reader guard, slab, slab type world placement, rectangular wall body, beam body, opening body, Sheet crop allocation, Sheet framed preview, roof body, Sheet crop index and Sheet selection outline pins in order");
const [correctionPin, profilePin, mappedPin, readerGuardPin, slabPin, slabTypePin, worldPlacementPin, wallBodyPin, beamBodyPin, openingBodyPin, sheetCropAllocationPin, sheetFramedPreviewPin, roofBodyPin, sheetCropIndexPin, sheetSelectionOutlinePin] = pins;
assert.ok(correctionPin);


type Change = { stage: "guest" | "host"; path: string; before: string | null; after: string; source?: "live" | "object" };
type Review = { schema: string; changes: Change[]; nativePin?: string; baseReviewSha256?: string; readerParentReviewSha256?: string };
const schema = JSON.parse(await readFile(join(folder, "bim-source-layer-review.schema.json"), "utf8"));
const ajv = new Ajv();
const validate = ajv.compile(schema);
const validateFollowup = ajv.compile({ ...schema, properties: { ...schema.properties, changes: { ...schema.properties.changes, minItems: 1 } } });

async function reviewAt(path: string, pin: string, check = validate): Promise<Review> {
  const bytes = await readFile(path);
  assert.equal(sha(bytes), pin, path);
  const review = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  assert.ok(check({ schema: review.schema, changes: review.changes }), JSON.stringify(check.errors));
  assert.equal(new Set(review.changes.map((row: Change) => row.path)).size, review.changes.length, "Repeated source review path");
  return review;
}

async function publishNewBytes(path: string, bytes: Uint8Array) {
  const work = await mkdtemp(join(dirname(path), "cr-"));
  try {
    const pending = join(work, "candidate");
    await writeFile(pending, bytes, { flag: "wx" });
    try {
      await link(pending, path);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      assert.ok((await lstat(path)).isFile(), "Expected an owned physical file");
      assert.equal(sha(await readFile(path)), sha(bytes), "Existing staged bytes differ");
    }
  } finally { await rm(work, { recursive: true, force: true }); }
}

const baseline = await reviewAt(join(generated, "bim-release-review-r09.json"), baselinePin);
const correction = await reviewAt(join(stage, "review.json"), correctionPin);
assert.equal(correction.nativePin, frozenPin);
const frozen = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(sha(frozen), frozenPin);
const { root: sourceRoot } = JSON.parse(frozen.toString("utf8"));
const paths = new Set(correction.changes.map(row => row.path));
assert.equal(paths.size, 2);
assert.ok(correction.changes.every(row => row.stage === "guest" && row.source === "object" && row.before));
const approvedPaths = new Set<string>();
for (const layer of successorSourceLayers(folder, baselinePin).slice(1)) {
  const reviewed = layer.reviewPin === baselinePin ? baseline : await reviewAt(layer.review, layer.reviewPin);
  for (const row of reviewed.changes) approvedPaths.add(row.path);
}
for (const path of paths) assert.ok(!approvedPaths.has(path), "Column correction overlaps selected r09 source: " + path);
const objects = join(generated, "sheet-objects");
for (const row of baseline.changes) {
  if (row.source === "object") assert.equal(sha(await readFile(join(objects, row.after))), row.after, row.path);
}
const selected = new Map(await Promise.all(correction.changes.map(async row => {
  assert.equal(sha(await readFile(join(sourceRoot, row.path))), row.before, row.path);
  const bytes = await readFile(join(stage, row.after));
  assert.equal(sha(bytes), row.after, row.path);
  return [row.path, { row, bytes }] as const;
})));
let previous = correctionPin;
const followups = [
  ["bim-ifc-column-type-profile-stage", profilePin],
  ["bim-ifc-column-mapped-body-stage", mappedPin],
  ["bim-ifc-column-reader-guard-stage", readerGuardPin],
  ["bim-ifc-slab-placement-stage", slabPin],
  ["bim-ifc-slab-type-stage", slabTypePin],
  ["bim-ifc-world-placement-stage", worldPlacementPin],
] as const;
for (const [directory, pin] of followups) {
  if (!pin) break;
  const followupStage = join(generated, directory);
  const added = await reviewAt(join(followupStage, "review.json"), pin, validateFollowup);
  assert.equal(added.baseReviewSha256, previous, "IFC column follow-up parent differs");
  if (directory === "bim-ifc-column-mapped-body-stage") assert.equal(added.readerParentReviewSha256, correctionPin);
  for (const row of added.changes) {
    const parent = selected.get(row.path);
    assert.ok(row.before && row.stage === "guest" && row.source === "object", row.path);
    if (parent) assert.equal(row.before, parent.row.after, row.path);
    else {
      assert.ok(!approvedPaths.has(row.path) && !row.path.includes("\\") && !row.path.includes(":") &&
        row.path.split("/").every(part => part && part !== "." && part !== ".."), "Unexpected follow-up path: " + row.path);
      assert.equal(sha(await readFile(join(sourceRoot, row.path))), row.before, row.path);
    }
    const bytes = await readFile(join(followupStage, row.after));
    assert.equal(sha(bytes), row.after, row.path);
    selected.set(row.path, { row: parent ? { ...row, before: parent.row.before } : row, bytes });
  }
  previous = pin;
}
const baselineObjects = new Map(baseline.changes.map(row => [row.path, row]));
const baselineReplacements = new Map<string, { row: Change; bytes: Buffer }>();
const currentReview = () => ({ schema: baseline.schema, changes: [...baseline.changes.map(row => baselineReplacements.get(row.path)?.row ?? row), ...[...selected.values()].map(item => item.row)] });
const patchStages = [
  ["bim-ifc-wall-body-patch", wallBodyPin, 2],
  ["bim-ifc-beam-body-patch", beamBodyPin, 2],
  ["bim-ifc-opening-body-patch", openingBodyPin, 2],
  ["bim-sheet-crop-allocation-patch", sheetCropAllocationPin, 2],
  ["bim-sheet-framed-preview-patch", sheetFramedPreviewPin, 6],
  ["bim-ifc-roof-body-patch", roofBodyPin, 3],
  ["bim-sheet-crop-index-patch", sheetCropIndexPin, 3],
  ["bim-sheet-selection-outline-patch", sheetSelectionOutlinePin, 2],
] as const;
let framedPreviewBase: string | undefined;
for (const [name, pin, count] of patchStages) {
  if (!pin) break;
  const currentPin = sha(Buffer.from(JSON.stringify(currentReview(), null, 2) + "\n"));
  if (name === "bim-sheet-framed-preview-patch") framedPreviewBase = currentPin;
  const basePin = name === "bim-ifc-roof-body-patch" ? framedPreviewBase : currentPin;
  const directory = join(generated, name);
  const metadata = await readFile(join(directory, "patch-stage.json"));
  assert.equal(sha(metadata), pin);
  const review = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(metadata));
  assert.equal(review.schema, "semio.bim.source-patch-stage/v1");
  assert.equal(review.baseReviewSha256, basePin);
  const patchBytes = await readFile(join(directory, "input.patch"));
  assert.equal(sha(patchBytes), review.patchSha256);
  const patches = parsePatch(new TextDecoder("utf-8", { fatal: true }).decode(patchBytes));
  assert.equal(patches.length, count);
  assert.equal(review.files.length, patches.length);
  const seen = new Set<string>();
  for (const [index, patch] of patches.entries()) {
    const { path, pre, post } = review.files[index];
    assert.ok(typeof path === "string" && !path.includes("\\") && !path.includes(":") &&
      path.split("/").every(part => part && part !== "." && part !== "..") &&
      !seen.has(path), "Unexpected candidate patch path");
    assert.equal(patch.oldFileName, "a/" + path);
    assert.equal(patch.newFileName, "b/" + path);
    const baselineRow = baselineObjects.get(path);
    const modifiesSheet = name === "bim-sheet-crop-allocation-patch" || name === "bim-sheet-framed-preview-patch" || name === "bim-sheet-crop-index-patch" || name === "bim-sheet-selection-outline-patch";
    assert.ok(!approvedPaths.has(path) || modifiesSheet && baselineRow?.source === "object", "Unexpected candidate patch ownership: " + path);
    const parent = selected.get(path) ?? baselineReplacements.get(path);
    const original = parent?.bytes ?? await readFile(baselineRow ? join(objects, baselineRow.after) : join(sourceRoot, path));
    assert.equal(sha(original), pre, path);
    const edited = applyPatch(new TextDecoder("utf-8", { fatal: true }).decode(original), patch, { fuzzFactor: 0 });
    assert.notEqual(edited, false, "Cannot apply exact candidate patch: " + path);
    const bytes = Buffer.from(edited as string);
    assert.equal(sha(bytes), post, path);
    if (baselineRow) baselineReplacements.set(path, { row: { ...baselineRow, after: post }, bytes });
    else selected.set(path, { row: { stage: "guest", path, before: parent?.row.before ?? pre, after: post, source: "object" }, bytes });
    seen.add(path);
  }
}
for (const { row, bytes } of [...selected.values(), ...baselineReplacements.values()]) await publishNewBytes(join(objects, row.after), bytes);
const reviewed = currentReview();
assert.ok(validate(reviewed), JSON.stringify(validate.errors));
const bytes = Buffer.from(JSON.stringify(reviewed, null, 2) + "\n");
const suffix = [correctionPin, profilePin, mappedPin, readerGuardPin].filter(pin => pin !== undefined).map(pin => pin.slice(0, 12)).join("-");
const name = slabPin ? "bim-release-review-r09-ifc-" + sha(bytes).slice(0, 20) : "bim-release-review-r09-column-" + suffix;
const path = join(generated, name + ".json");
assert.ok(path.length <= 256, "BIM review output path exceeds 256 characters");
await publishNewBytes(path, bytes);
console.log(JSON.stringify({ path, pin: sha(bytes), base: baselinePin, correction: correctionPin, profile: profilePin, mapped: mappedPin, readerGuard: readerGuardPin, slab: slabPin, slabType: slabTypePin, worldPlacement: worldPlacementPin, wallBody: wallBodyPin, beamBody: beamBodyPin, openingBody: openingBodyPin, sheetCropAllocation: sheetCropAllocationPin, sheetFramedPreview: sheetFramedPreviewPin, roofBody: roofBodyPin, sheetCropIndex: sheetCropIndexPin, sheetSelectionOutline: sheetSelectionOutlinePin, changes: reviewed.changes.length }));
