/** 🧾 Validates completed Draw journey reports and their retained artifacts. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";

const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const sha = value => typeof value === "string" && /^[a-f0-9]{64}$/.test(value);
const identical = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const viewerSteps = ["initial-editor", "viewer-visible", "viewer-wheel-zoom", "editor-restored"];
export async function verifyJourneyReport({ role, locale, origin, output, pin, cores, fixture }) {
  const reportBytes = await readFile(join(output, "report.json"));
  const report = JSON.parse(reportBytes.toString("utf8"));
  assert.equal(report.locale, locale);
  assert.equal(new URL(report.url).origin, new URL(origin).origin);
  assert.equal(new URL(report.url).searchParams.get("plugin"), "draw");
  assert.deepEqual(report.errors, []);
  assert(!report.failure);
  const artifacts = {};
  async function artifact(name, prefix) {
    const bytes = await readFile(join(output, name));
    assert(bytes.length > prefix.length && bytes.subarray(0, prefix.length).equals(prefix), `Invalid ${name}`);
    artifacts[name] = { bytes: bytes.length, sha256: digest(bytes) };
  }
  const png = Buffer.from([137,80,78,71,13,10,26,10]);
  if (role === "editor") {
    assert.deepEqual(report.steps.map(row => row.step), fixture.steps);
    assert(report.steps.every(row => row.ready === fixture.ready && row.locale === locale && row.error == null));
    assert.equal(report.documentLoads, fixture.documentLoads);
    assert(report.persistence && report.persistence.eventLogBytes - report.persistence.beforeEventBytes >= fixture.persistence.minimumEventGrowthBytes);
    const events = await stat(join(output, "document/.semio/events.semio"));
    assert(Number.isSafeInteger(report.persistence.beforeEventBytes) && report.persistence.beforeEventBytes >= 0 && Number.isSafeInteger(report.persistence.eventLogBytes));
    assert(events.size >= report.persistence.eventLogBytes);
    assert(report.export && report.export.changedPixels > 0 && identical(report.restored, report.export.after));
    for (const image of [report.export.before, report.export.after]) assert(image && Number.isInteger(image.width) && image.width > 0 && Number.isInteger(image.height) && image.height > 0 && sha(image.digest));
    for (const name of ["before.pdf", "drawing.pdf", "reopened.pdf"]) await artifact(name, Buffer.from("%PDF-"));
    for (const name of ["rectangle.png", "reload.png"]) await artifact(name, png);
    artifacts.events = { bytes: events.size, sha256: digest(await readFile(join(output, "document/.semio/events.semio"))) };
  } else {
    assert.equal(role, "viewer");
    assert.equal(report.result, "passed");
    assert.equal(report.componentSha256, pin);
    assert.deepEqual(report.steps.map(row => row.step), viewerSteps);
    assert(report.steps.every(row => row.evidence && typeof row.evidence === "object"));
    assert.equal(cores.length, 3);
    for (const core of cores) {
      const matches = report.cores.filter(row => row.name === core.name);
      assert(matches.length > 0);
      for (const row of matches) {
        assert.equal(row.status, 200); assert.equal(row.bytes, core.bytes); assert.equal(row.sha256, core.sha256);
        const actual = new URL(row.requestUrl), expected = new URL(core.url);
        assert.equal(actual.origin, expected.origin); assert.equal(actual.pathname, expected.pathname);
      }
    }
    assert(report.cores.every(row => cores.some(core => core.name === row.name)));
    for (const name of ["viewer.png", "zoom.png", "editor.png"]) await artifact(name, png);
  }
  return { reportSha256: digest(reportBytes), artifacts };
}
