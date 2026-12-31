import assert from "node:assert/strict";

export class LiveStockCountInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "LiveStockCountInconclusive"; this.evidence = evidence; }
}

/** 🧮️ Observes stock and part counts on the same active solver run. */
export async function inspectLiveStockCount(page, dimension, { startNest } = {}) {
  const workLimit = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.workLimit.control"]`).first();
  if (!await workLimit.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await workLimit.waitFor({ state: "visible" });
  await workLimit.fill("1000000");
  await workLimit.press("Enter");
  assert.equal(await workLimit.inputValue(), "1000000", "Work limit must be committed");
  const prefix = await startNest(page);
  const evidence = { runStatusKey: prefix + ".status", workLimit: 1000000, samples: [], edits: [] };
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
    const row = page.getByRole("row").filter({ has: page.getByText(label, { exact: true }) });
    const kind = page.locator(`[data-ui-node-key="${key}"]:visible`).first();
    const selection = kind.locator('[data-slot="tree-label"]').first();
    const input = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.quantity.control"]:visible`).first();
    const inspectorLabel = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.label.control"]:visible`).first();
    const open = async () => {
      if (!await kind.isVisible()) await page.getByRole("button", { name: "Artifact", exact: true }).click();
      await selection.click();
      if (!await inspectorLabel.isVisible() && !await workLimit.isVisible()) {
        await page.getByRole("button", { name: "Inspection", exact: true }).click();
      }
      try {
        await page.waitForFunction(({ dimension, label }) => [...document.querySelectorAll(
          `[data-ui-node-key="nest-nest${dimension}-inspector.label.control"]`
        )].some(field => field.getClientRects().length > 0 && field.value === label), { dimension, label }, { timeout: 5000 });
        await input.waitFor({ state: "visible" });
      } catch (error) {
        const observed = await inspectorLabel.evaluateAll(fields => fields.map(field => field.value));
        const selected = await kind.getAttribute("aria-selected").catch(() => null);
        throw new Error(`The ${label} inspector did not open: fields=${JSON.stringify(observed)}, selected=${selected}`, { cause: error });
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
    evidence.edits.push({ label, original, changed: original + 1, restored: original });
  };
  await edit("parts", dimension === "2d" ? "part:back" : "part:carton-fragile", dimension === "2d" ? "Back panel" : "Glassware carton", false);
  await edit(dimension === "2d" ? "stock" : "containers", dimension === "2d" ? "stock:back-board" : "container:euro-pallet", dimension === "2d" ? "HDF board 8 mm" : "Euro pallet 1200 x 800", true);
  return evidence;
}
