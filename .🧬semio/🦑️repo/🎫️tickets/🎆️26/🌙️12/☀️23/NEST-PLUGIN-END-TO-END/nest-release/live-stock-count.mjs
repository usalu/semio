import assert from "node:assert/strict";

export class LiveStockCountInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "LiveStockCountInconclusive"; this.evidence = evidence; }
}

/** 🧮️ Observes stock and part counts on the same active solver run. */
export async function inspectLiveStockCount(page, dimension, { startupTimeout = 90000 } = {}) {
  const workLimit = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.workLimit.control"]`).first();
  if (!await workLimit.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await workLimit.waitFor({ state: "visible" });
  if (dimension === "3d") {
    const stall = page.locator(`[data-ui-node-key="nest-nest3d-inspector.stallRounds.control"]`).first();
    await stall.waitFor({ state: "visible" });
    await stall.fill("10000");
    await stall.press("Enter");
    assert.equal(await stall.inputValue(), "10000", "Stall rounds must be committed");
  }
  await workLimit.fill("1000000");
  await workLimit.press("Enter");
  assert.equal(await workLimit.inputValue(), "1000000", "Work limit must be committed");
  const start = page.getByRole("button", { name: "Start", exact: true });
  if (!await start.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  const previous = await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').evaluateAll(nodes => nodes.map(node => node.getAttribute("data-ui-node-key")));
  await start.click();
  const runStatusKey = await page.waitForFunction(previous => [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')].map(node => node.getAttribute("data-ui-node-key")).find(key => /^framework\.toolRun\.\d+\.status$/.test(key ?? "") && !previous.includes(key)), previous).then(handle => handle.jsonValue());
  const evidence = { runStatusKey, settings: { workLimit: "1000000", ...(dimension === "3d" ? { stallRounds: "10000" } : {}) }, samples: [], edits: [] };
  const status = page.locator(`[data-ui-node-key="${evidence.runStatusKey}"]`);
  const active = async label => {
    if (!await status.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
    await status.waitFor({ state: "visible" });
    const text = (await status.innerText()).trim();
    evidence.samples.push({ label, status: text, at: new Date().toISOString() });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new LiveStockCountInconclusive(label + ": run finished", evidence);
    assert.match(text, /^Running\b/, label + ": same run must be Running");
  };
  const edit = async (window, key, label, fraction) => {
    const tab = page.locator(`[data-slot="mode-dock-tab"][data-window-id="nest${dimension}-${window}"]`).first();
    const row = page.locator(`[data-row-id="${key}"]:visible`).filter({ has: page.getByText(label, { exact: true }) }).first();
    const input = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.quantity.control"]:visible`).first();
    const inspectorLabel = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.label.control"]:visible`).first();
    const selectionLatencyMs = [];
    const inspection = page.getByRole("button", { name: "Inspection", exact: true });
    const open = async () => {
      if (await inspection.getAttribute("aria-pressed") !== "true" && !await workLimit.isVisible() && !await inspectorLabel.isVisible()) {
        await inspection.click();
        await page.waitForFunction(() => [...document.querySelectorAll('button[data-active="true"], button[aria-pressed="true"]')]
          .some(button => button.getAttribute("aria-label") === "Inspection" || button.textContent?.trim() === "Inspection"), null, { timeout: 5000 });
      }
      const started = performance.now();
      if (await row.getAttribute("data-active") !== "true") await row.getByText(label, { exact: true }).click();
      try {
        await page.waitForFunction(({ dimension, label }) => [...document.querySelectorAll(
          `[data-ui-node-key="nest-nest${dimension}-inspector.label.control"]`
        )].some(field => field.getClientRects().length > 0 && field.value === label), { dimension, label }, { timeout: startupTimeout });
        await input.waitFor({ state: "visible" });
        selectionLatencyMs.push(Math.round(performance.now() - started));
      } catch (error) {
        const observed = await page.locator(`input[data-ui-node-key^="nest-nest${dimension}-inspector."]:visible`)
          .evaluateAll(fields => fields.map(field => [field.getAttribute("data-ui-node-key"), field.value]));
        const selected = await row.getAttribute("data-active").catch(() => null);
        const pressed = await inspection.getAttribute("aria-pressed");
        throw new Error(`The ${label} inspector did not expose a matching editable quantity: fields=${JSON.stringify(observed)}, row active=${selected}, inspection pressed=${pressed}`, { cause: error });
      }
    };
    await active("before " + label);
    await tab.getByRole("tab").click();
    await open();
    const original = Number(await input.inputValue());
    assert.ok(Number.isSafeInteger(original) && original > 0);
    const shown = (row, value) => row.getByRole("cell", { name: fraction ? new RegExp(`^\\d+/${value}$`) : String(value), exact: true });
    await shown(row, original).waitFor({ state: "visible" });
    await input.fill(String(original + 1)); await input.press("Enter");
    await shown(row, original + 1).waitFor({ state: "visible" });
    await active("after " + label + " edit");
    await open();
    assert.equal(Number(await input.inputValue()), original + 1);
    await input.fill(String(original)); await input.press("Enter");
    await shown(row, original).waitFor({ state: "visible" });
    await active("after " + label + " restore");
    await open();
    assert.equal(Number(await input.inputValue()), original, label + " restored quantity must survive reselection");
    await active("after " + label + " restore verification");
    evidence.edits.push({ label, original, changed: original + 1, restored: original, selectionLatencyMs });
  };
  const guardedEdit = async (...args) => {
    try { await edit(...args); }
    catch (error) {
      if (error instanceof LiveStockCountInconclusive) throw error;
      await active(args[2] + " assertion interrupted");
      throw error;
    }
  };
  await guardedEdit("parts", dimension === "2d" ? "part:back" : "part:carton-fragile", dimension === "2d" ? "Back panel" : "Glassware carton", false);
  await guardedEdit(dimension === "2d" ? "stock" : "containers", dimension === "2d" ? "stock:back-board" : "container:euro-pallet", dimension === "2d" ? "HDF board 8 mm" : "Euro pallet 1200 x 800", true);
  evidence.outcome = "passed";
  return evidence;
}
