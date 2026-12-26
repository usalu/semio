/** ⏱️ Cold open of the Family House on two servers, taking turns: the time to the first plan (the plan's picture stands and the page is ready) and until complete (the tool result shows too), as `targets.ts`
 * defines them, each open in a new browser with an empty cache, with the load of the machine. usage from the repository root: bun startup.mjs <out.json> <label=url> <label=url> [runs each]. */
import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
import { loadavg } from "node:os";
import { installProbe, messageBytes } from "../bim-editor-speed.ts";

const [out, first, second, runs = "3"] = process.argv.slice(2), sites = [first, second].map((pair) => pair.split("=")), rows = [];
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");

/** 🩺️ Notes when the page is ready, when the plan's picture last changed before standing 1.5 s, and when the tool result shows. */
function watchOpening(planId) {
  const opening = { readyMs: null, resultMs: null, usableMs: null, completeMs: null };
  window.opening = opening;
  const surface = () => document.querySelector(`[data-surface-id^="window:"][data-surface-id$='"${planId}"]']`);
  let hash = null, since = 0;
  const watch = () => {
    if (opening.completeMs !== null) return;
    const at = performance.now(), found = surface(), frame = found?.closest('[data-slot="window"]');
    if (opening.readyMs === null && document.querySelector("[data-semio-os-ready]")) opening.readyMs = at;
    const picture = found && "__bimSpeed" in window && !found.querySelector("progress") ? window.__bimSpeed.read(planId) : null;
    if (!picture || picture.blank) hash = null;
    else if (picture.hash !== hash) { hash = picture.hash; since = at; }
    const result = frame?.querySelector('[data-slot="window-tool-result"]');
    if (opening.resultMs === null && result?.textContent?.trim() && result.checkVisibility({ opacityProperty: true, visibilityProperty: true })) opening.resultMs = at;
    if (hash !== null && at - since >= 1500 && opening.readyMs !== null && opening.resultMs !== null) { opening.usableMs = Math.max(since, opening.readyMs); opening.completeMs = Math.max(opening.usableMs, opening.resultMs); }
    requestAnimationFrame(watch);
  };
  requestAnimationFrame(watch);
}

for (let index = 1; index <= Number(runs); index += 1) for (const [label, url] of sites) {
  const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" });
  await context.addInitScript(`(${installProbe})(${messageBytes}, false)`);
  await context.addInitScript(watchOpening, "bim-edit-plan");
  const page = await context.newPage(), errors = [], row = { label, index, load: Math.round(loadavg()[0] * 10) / 10 };
  page.on("pageerror", (error) => errors.push(String(error).slice(0, 160)));
  try {
    await page.goto(`${url.replace(/\/+$/u, "")}/?example=house`, { waitUntil: "domcontentloaded", timeout: 300000 });
    await page.waitForFunction(() => window.opening.completeMs !== null, null, { timeout: 300000, polling: 250 });
    Object.assign(row, await page.evaluate(() => ({ plan: Math.round(window.opening.usableMs) / 1000, complete: Math.round(window.opening.completeMs) / 1000 })), { house: await page.getByRole("combobox").filter({ hasText: /House|Haus/u }).first().innerText({ timeout: 3000 }).catch(() => null) });
  } catch (error) { row.stopped = String(error.message).split("\n")[0]; }
  row.errors = errors.length;
  console.log(JSON.stringify(row)); rows.push(row);
  writeFileSync(out, JSON.stringify(rows, null, 1));
  await browser.close();
}
for (const [label] of sites) {
  const median = (key) => rows.filter((row) => row.label === label && row[key] !== undefined).map((row) => row[key]).sort((a, b) => a - b)[Math.floor(Number(runs) / 2)];
  console.log(`[startup] ${label}: plan ${median("plan")} s, complete ${median("complete")} s (median of ${runs})`);
}
