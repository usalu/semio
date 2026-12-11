/** 🧪 Validate the WGPU Drawing acceptance contract using independent JSON Schema validation. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const Ajv = createRequire(import.meta.url)("ajv");
const schema = JSON.parse(readFileSync(new URL("./wgpu-page-drawing-retirement.schema.json", import.meta.url), "utf8"));
const validate = new Ajv({ allErrors: true }).compile(schema);
const complete = {
  currentPublication: { admittedBefore: true, admittedAfter: true },
  mountedPageDrawing: { sameOwnerAndPage: true, rectangleAndEllipseAndPanExposed: true, blueprintSceneAndPointerTargetObserved: true },
  toolRetirement: { draftObserved: true, switchWhilePointerHeld: true, releaseAfterSwitchBack: true, svgGeometryUnchanged: true },
  panRetirement: { draftObserved: true, switchWhilePointerHeld: true, releaseAfterSwitchBack: true, svgGeometryUnchanged: true },
  freshGesture: { previewObserved: true, releaseAddedExactlyOneShape: true },
};
assert.equal(validate(complete), true, JSON.stringify(validate.errors));
for (const [section, properties] of Object.entries(complete)) for (const key of Object.keys(properties)) {
  const missing = structuredClone(complete);
  delete missing[section][key];
  assert.equal(validate(missing), false, section + "." + key + " is required");
  const failed = structuredClone(complete);
  failed[section][key] = false;
  assert.equal(validate(failed), false, section + "." + key + " must pass");
}
const extra = structuredClone(complete);
extra.toolRetirement.guessedEvidence = true;
assert.equal(validate(extra), false, "unknown evidence is rejected");
console.log("WGPU Page Drawing retirement contract accepts complete evidence and rejects missing, failed and unknown claims.");
