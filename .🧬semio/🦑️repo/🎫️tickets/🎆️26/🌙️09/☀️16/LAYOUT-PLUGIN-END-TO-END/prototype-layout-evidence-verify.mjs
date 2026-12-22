import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { validateMedia } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/media.mjs";

const [reportPath] = process.argv.slice(2);
assert.ok(reportPath, "A complete Layout acceptance report is required");
const report = JSON.parse(await readFile(reportPath));
const steps = Array.from({ length: 11 }, (_, i) => `A${i + 1}`);
assert.deepEqual(report.steps.map(step => step.id), steps, "A1 through A11 must run in order");
assert.deepEqual(report.steps.filter(step => step.ok !== true).map(step => step.id), [], "Every Layout journey step must pass");

const downloads = report.steps[8].evidence;
const media = {};
for (const [command, kind] of [["exportPdf", "pdf"], ["exportSvg", "svg"], ["exportPng", "png"]]) {
  const evidence = downloads[command];
  assert.equal(evidence.ok, true, `${kind} download passed`);
  if (kind === "pdf") assert.equal(evidence.expectedPages, 3, "The added page belongs in the PDF");
  const file = basename(evidence.file);
  const bytes = await readFile(join(dirname(reportPath), file));
  assert.equal(bytes.length, evidence.bytes, `${kind} download matches the observed length`);
  media[kind] = { file, ...await validateMedia(kind, bytes, evidence.expectedPages) };
}
assert.equal(media.svg.width, media.png.width, "SVG and PNG page widths");
assert.equal(media.svg.height, media.png.height, "SVG and PNG page heights");
console.log(JSON.stringify({ url: report.url, run: report.run, steps, media, console: report.console }));
