/** 🔍️ Exercises the downloaded SVG geometry witness in real Chromium. */
import assert from "node:assert/strict";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { inspectSvgDownload } from "./g2d-svg-download";
import fixture from "./svg-export-contract.json";

const browser = await launchBrowserV1();
try {
  const page = await browser.newPage();
  const expected = fixture.history[1]!;
  const svg = (width: number, close = "z") =>
    '<svg xmlns="http://www.w3.org/2000/svg" width="63" height="42"><path d="M0 0 L' + width +
    ' 0 L' + width + ' 10 L0 10 ' + close + '"/></svg>';
  assert.deepEqual(await page.evaluate(inspectSvgDownload, { contents: svg(31), expected }), {
    dimensions: [63, 42], points: [[0, 0], [31, 0], [31, 10], [0, 10], [0, 0]],
  });
  await assert.rejects(page.evaluate(inspectSvgDownload, { contents: svg(30), expected }), /path differs/);
  await assert.rejects(page.evaluate(inspectSvgDownload, { contents: svg(31, ""), expected }), /path is open/);
  await assert.rejects(page.evaluate(inspectSvgDownload, { contents: svg(31).replace('height="42"', 'height="41"'), expected }), /page dimensions/);
  console.log("Chromium verified the edited SVG and rejected stale geometry, an open path, and the wrong page size.");
} finally {
  await browser.close();
}
