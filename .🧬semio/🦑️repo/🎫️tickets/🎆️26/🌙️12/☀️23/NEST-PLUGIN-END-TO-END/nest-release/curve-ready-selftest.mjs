import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectCurveReady } from "./curve-observation.mjs";

const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
try {
  const page = await browser.newPage();
  const run = "framework.toolRun.2";
  const startNest = async () => run;
  const ready = startupTimeout => inspectCurveReady(page, { startupTimeout, startNest });
  await page.setContent(`<button role="tab">Layout</button>
    <div data-ui-node-key="framework.toolRun.1.status">Running · Curve ready (6/6)</div>
    <div data-ui-node-key="${run}.status">Running · Compressing (3/6)</div>
    <div role="progressbar" data-ui-node-key="${run}.progress" aria-valuetext="Compressing"></div>`);
  await assert.rejects(ready(250), /Timeout/);
  const replace = (attribute, target, label) => page.evaluate(({ attribute, target, label }) => {
    const element = document.querySelector(`[data-ui-node-key="${target}"]`);
    if (attribute === "text") element.textContent = label;
    else element.setAttribute(attribute, label);
  }, { attribute, target, label });
  await replace("text", `${run}.status`, "Complete, ready to finalize");
  await replace("aria-valuetext", `${run}.progress`, "Curve ready (6/6), 100%");
  assert.deepEqual(await ready(2000), { run, status: "Complete, ready to finalize", value: "Curve ready (6/6), 100%" });
  await replace("text", `${run}.status`, "Running · Curve ready (6/6)");
  await replace("aria-valuetext", `${run}.progress`, "");
  assert.equal((await ready(2000)).status, "Running · Curve ready (6/6)");
  console.log("Curve-ready probe passed: current run only, status and accessible progress paths.");
} finally {
  await browser.close();
}
