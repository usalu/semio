import assert from "node:assert/strict";
import { test } from "node:test";
import { cropSteps } from "./pdf-crop-document-witness.mjs";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";
import contract from "./pdf-crop-document-cases.json" with { type: "json" };

const file = mode => {
  const full = Array.from({ length: contract.pages }, () => contract.media.slice());
  const crop = [{}, {}].map(() => full.map(box => box.slice()));
  if (mode === "cropped") for (const boxes of crop) boxes[0] = contract.crop.slice();
  const sha256 = "a".repeat(64), bytes = 1200;
  return { bytes, sha256, readback: { bytes, sha256, mode, pages: contract.pages,
    readers: ["pypdf", "PyMuPDF"].map((name, index) => ({ name, media: full.map(box => box.slice()), crop: crop[index] })) } };
};
const cases = [
  ["complete", rows => rows, true],
  ["missing crop evidence", rows => [rows.at(-1)], false],
  ["later page cropped", rows => { rows[4].evidence.readback.readers[0].crop[2] = contract.crop; return rows; }, false],
  ["both readers report an altered media box", rows => { for (const reader of rows[4].evidence.readback.readers) reader.media[0][2] = 630; return rows; }, false],
  ["wrong saved digest", rows => { rows[5].evidence.readback.sha256 = "b".repeat(64); return rows; }, false],
  ["lost reopened file", rows => rows.filter((_, index) => index !== 5), false],
  ["still cropped after reset", rows => { rows[6].evidence = file("cropped"); return rows; }, false],
  ["invalid preview math", rows => { rows[2].evidence.outsideChange = 250; return rows; }, false],
  ["duplicate pointer result", rows => [...rows, rows[1]], false],
  ["reopen evidence precedes Save", rows => { [rows[4], rows[5]] = [rows[5], rows[4]]; return rows; }, false],
  ["retry lost Apply", rows => { rows[3].evidence.retryEnabled = false; return rows; }, false],
  ["retry changed preview", rows => { rows[3].evidence.retryPreview[0] += 9; return rows; }, false],
  ["retry committed crop early", rows => { rows[3].evidence.afterRetry = file("cropped"); return rows; }, false],
  ["missing console evidence", rows => rows.slice(0, -1), false],
  ["counts match but content does not", rows => { rows[4].evidence.readback.readers[0].crop[0][0]++; return rows; }, false],
];

for (const locale of ["en", "de"]) {
  const job = plan(["--site", "candidate", "--run", "preview", "--gates", "previews"]).jobs.find(item => item.name === "previews-" + locale);
  for (const [name, transform, expected] of cases) test(locale + " " + name, () => {
    const checked = [
      { initiallyDisabled: true, smallDragDisabled: true },
      { becameEnabled: true },
      { base: [210, 230], preview: [170, 229], outsideChange: 40, insideChange: 1 },
      { retryEnabled: true, retryStable: true, preview: [170, 229], retryPreview: [170, 229], beforeRetry: file("reset"), afterRetry: file("reset") },
      { ...file("cropped"), markerBefore: { count: 800 }, markerAfter: { count: 780 } },
      { ...file("cropped"), notice: "shell.documentTransfer.file-opened|fixture" },
      file("reset"),
    ];
    const rows = cropSteps.map((step, index) => ({ step: locale + ": " + step, pass: true, evidence: checked[index] }));
    rows.push({ step: locale + " crop: no console errors beyond known noise", pass: true, evidence: { faults: [] } });
    assert.equal(validateJobEvidence(job, transform(rows)).pass, expected);
  });
}
