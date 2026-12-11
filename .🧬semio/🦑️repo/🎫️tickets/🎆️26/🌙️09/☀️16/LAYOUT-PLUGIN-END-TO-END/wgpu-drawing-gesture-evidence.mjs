/** 🧾 Seals browser gesture observations after the launcher verifies both publication cuts. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const Ajv = createRequire(import.meta.url)("ajv");
const schema = JSON.parse(readFileSync(new URL("./wgpu-page-drawing-retirement.schema.json", import.meta.url), "utf8"));
const validate = new Ajv().compile(schema);

export function drawingRetirementEvidence(report, currentPublication) {
  assert.equal(report.complete, true, "browser retirement journey completed");
  const rows = report.steps.filter(row => row.step === "demo-drawing-retirement");
  assert.equal(rows.length, 1, "one completed browser retirement step");
  const [row] = rows;
  const { detail, state } = row;
  assert.ok(detail.owner && detail.owner === state.ownerWindowId && detail.pageId, "retirement remains on the exact Blueprint page");
  assert.deepEqual(row.faults, [], "browser retirement reported no faults");
  const retirement = ({ draftObserved, switchWhilePointerHeld, releaseAfterSwitchBack, svgGeometryUnchanged }) => ({
    draftObserved, switchWhilePointerHeld, releaseAfterSwitchBack, svgGeometryUnchanged,
  });
  const result = {
    currentPublication,
    mountedPageDrawing: detail.mountedPageDrawing,
    toolRetirement: retirement(detail.toolRetirement),
    panRetirement: retirement(detail.panRetirement),
    freshGesture: {
      previewObserved: detail.freshGesture.previewObserved,
      releaseAddedExactlyOneShape: detail.freshGesture.releaseAddedExactlyOneShape,
    },
  };
  assert.ok(validate(result), JSON.stringify(validate.errors));
  return result;
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [, , reportPath, outputPath] = process.argv;
  const report = JSON.parse(readFileSync(reportPath, "utf8"));
  const result = drawingRetirementEvidence(report, { admittedBefore: true, admittedAfter: true });
  writeFileSync(outputPath, JSON.stringify(result, null, 2) + "\n", { flag: "wx" });
}
