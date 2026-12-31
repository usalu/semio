import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectFillTool } from "./fill-tool-observation.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
try {
  const page = await browser.newPage(); page.setDefaultTimeout(500);
  await page.setContent(`<button onclick="document.getElementById('fill').hidden=false">Tool</button><button id="fill" hidden onclick="document.getElementById('runs').hidden=false">Fill Remaining</button><button id="runs" hidden onclick="document.getElementById('start').hidden=false">Tool runs</button><section id="start" data-ui-node-key="framework.toolRun.ready" aria-label="Fill Remaining" hidden><button data-ui-node-key="framework.toolRun.ready.toolRunStart">Start</button></section>`);
  assert.equal((await inspectFillTool(page)).modeTool, "fill-volume");
  await page.setContent(`<button>Tool</button>`);
  await assert.rejects(() => inspectFillTool(page));
  console.log("PASS: fill tool control and ready panel; absent tool rejected");
} finally { await browser.close(); }
