import assert from "node:assert/strict";
import { appendFile, mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { modelChecks } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/checks-model.mjs";

const resultOnly = process.argv.includes("--diagnostic-result-action");
const selectionOnly = process.argv.includes("--diagnostic-selection");
const diagnostic = resultOnly || selectionOnly || process.argv.includes("--diagnostic-unarm");
const url = process.argv.slice(2).find(arg => !arg.startsWith("--")) ?? "http://127.0.0.1:6248/?plugin=fem2d&role=editor";
const app = { ...APPS["2d"], url };
const name = resultOnly ? "results-action-window-unarmed" : selectionOnly ? "selection-policy-unarmed" : diagnostic ? "unarmed-diagnostic" : "direct-select-armed";
const out = fileURLToPath(new URL("./🗑️generated/fem2d-palette-" + name + "/", import.meta.url));
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const context = new Ctx(app, browser, { out, shots: out });
const ids = resultOnly ? ["setResultDisplay"] : selectionOnly ? ["setSelectionMode", "setGranularity"] : diagnostic
  ? ["clearSelection", "selectAll", "translateSelection", "rotateSelection", "scaleSelection"]
  : ["clearSelection", "selectAll", "setSelectionMode", "setGranularity", "translateSelection", "rotateSelection", "scaleSelection", "setResultDisplay"];
const checks = new Map(modelChecks(app).map(check => [check.id, check]));
const panel = windowName => windowName === "Model" ? context.modelPanel() : context.page.getByRole("tabpanel", { name: windowName, exact: true });
const direct = windowName => panel(windowName).getByRole("button", { name: "Direct Select", exact: true });
const utilityToggle = windowName => panel(windowName).getByRole("button", { name: /^Utilities/ }).first();

async function observeSelectionTool(windowName) {
  if (!await direct(windowName).isVisible().catch(() => false)) {
    const hit = await utilityToggle(windowName).evaluate(button => {
      const rect = button.getBoundingClientRect();
      const top = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2);
      return { bounds: [rect.x, rect.y, rect.width, rect.height], top: top?.textContent?.trim().slice(0, 60), directHit: button.contains(top) };
    });
    await appendFile(out + "/activation.jsonl", JSON.stringify({windowName,...hit}) + "\n");
    if (hit.directHit) await utilityToggle(windowName).click({ timeout: 10000 });
    else await utilityToggle(windowName).press("Enter", { timeout: 10000 });
  }
  await direct(windowName).waitFor({ state: "visible", timeout: 10000 });
  return await direct(windowName).getAttribute("aria-pressed") === "true";
}

try {
  await context.init();
  await context.boot(180000);
  const windowName = resultOnly ? "Results" : "Model";
  if (resultOnly) await context.panel(windowName, true);
  assert.equal(await observeSelectionTool(windowName), true, "Direct Select is the authored initial utility of " + windowName);
  if (diagnostic) {
    await direct(windowName).click({ timeout: 10000 });
    assert.ok(await context.until(async () => !(await observeSelectionTool(windowName)), 12000) >= 0, "Direct Select unarmed in the diagnostic");
  }

  let failures = 0;
  for (const id of ids) {
    const check = checks.get("act." + id);
    assert.ok(check, "Missing matrix check for " + id);
    const mark = context.mark();
    const before = Date.now();
    let result;
    try {
      result = await check.run(context);
    } catch (error) {
      result = { pass: false, observed: String(error).slice(0, 1700) };
    }
    const con = context.consoleSince(mark);
    const passed = result.pass === true && con.fatal === 0;
    if (!passed) failures++;
    const row = { id, passed, diagnostic, durationMs: Date.now() - before, observed: result.observed, console: con };
    await appendFile(out + "/results.jsonl", JSON.stringify(row) + "\n");
    console.log(JSON.stringify(row));
  }
  if (!diagnostic) assert.equal(await observeSelectionTool(windowName), true, "Direct Select remains armed after running the palette");
  assert.equal(failures, 0, "every palette workflow passed");
} finally {
  await browser.close();
}

