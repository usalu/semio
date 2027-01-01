import assert from "node:assert/strict";

export class Live2dInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "Live2dInconclusive"; this.evidence = evidence; }
}

/** 🪺️ Observes copy pinning and stock edits on the same active 2D run. */
export async function inspectLive2d(page, { startupTimeout = 90000 } = {}) {
  const evidence = { settings: {}, samples: [], copy: "copy:back#0", stock: "HDF board 8 mm" };
  const field = key => page.locator(`[data-ui-node-key="nest-nest2d-inspector.${key}"]`).first();
  const limit = field("workLimit.control");
  if (!await limit.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await limit.waitFor({ state: "visible", timeout: startupTimeout });
  await limit.fill("1000000");
  await limit.press("Enter");
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await limit.waitFor({ state: "visible", timeout: startupTimeout });
  evidence.settings.workLimit = await limit.inputValue();
  assert.equal(evidence.settings.workLimit, "1000000", "Work limit must persist across panel remount");
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  await page.locator('[data-ui-node-key="framework.toolRun.ready.toolRunStart"]').click();
  const first = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]:not([data-ui-node-key="framework.toolRun.ready.status"]):visible').first();
  await first.waitFor({ state: "visible", timeout: startupTimeout });
  evidence.runStatusKey = await first.getAttribute("data-ui-node-key");
  assert.match(evidence.runStatusKey ?? "", /^framework\.toolRun\.\d+\.status$/);
  const status = page.locator(`[data-ui-node-key="${evidence.runStatusKey}"]`);
  const running = async label => {
    if (!await status.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
    await status.waitFor({ state: "visible", timeout: startupTimeout });
    const text = (await status.innerText()).trim();
    const progress = page.locator(`[data-ui-node-key="${evidence.runStatusKey.replace(/\.status$/, ".progress-value")}"]`);
    const progressText = await progress.isVisible() ? (await progress.innerText()).trim() : null;
    evidence.samples.push({ label, status: text, progress: progressText, at: new Date().toISOString() });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new Live2dInconclusive(`${label}: the run finished before the live assertion completed`, evidence);
    assert.match(text, /^Running\b/, `${label}: expected the same run to remain Running`);
  };
  const selectCopy = async () => {
    const copy = page.locator('[data-ui-node-key="copy:back#0"]:visible').first();
    if (!await copy.isVisible()) await page.getByRole("button", { name: "Artifact", exact: true }).click();
    await copy.waitFor({ state: "visible", timeout: startupTimeout });
    await copy.locator('[data-slot="tree-label"]').first().click();
    const state = field("state");
    if (!await state.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await state.waitFor({ state: "visible", timeout: startupTimeout });
    return state;
  };
  const change = async (action, expected) => {
    const state = await selectCopy();
    const button = field(action);
    if (await button.isVisible()) await button.getByText(action === "pin" ? "Pin" : "Unpin", { exact: true }).click();
    else { await page.getByRole("tab", { name: "Layout", exact: true }).focus(); await page.keyboard.press(action === "pin" ? "p" : "u"); }
    await state.filter({ hasText: expected }).waitFor({ state: "visible", timeout: startupTimeout });
  };
  const attempt = async (label, action) => { try { await action(); } catch (error) { await running(`${label} did not become visible`); throw error; } };
  await running("before work limit edit");
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await limit.waitFor({ state: "visible", timeout: startupTimeout });
  assert.equal(await limit.inputValue(), "1000000", "The started run must retain its initial work limit");
  await limit.fill("1100000"); await limit.press("Enter");
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  await running("after work limit edit");
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await limit.waitFor({ state: "visible", timeout: startupTimeout });
  evidence.settings.runningWorkLimit = await limit.inputValue();
  assert.equal(evidence.settings.runningWorkLimit, "1100000", "The running work limit must persist across panel remount");
  await running("after work limit remount");
  await running("before pin");
  await attempt("pin", async () => { const state = await selectCopy(); await state.filter({ hasText: /^(Waiting|free)$/ }).waitFor({ state: "visible", timeout: startupTimeout }); await change("pin", /^(Reserved|pinned) \[P\]$/); });
  await running("after pin");
  await attempt("unpin", () => change("unpin", /^(Waiting|free)$/));
  await running("after unpin");
  const openStock = async () => {
    await page.locator('[data-slot="mode-dock-tab"][data-window-id="nest2d-stock"]').first().getByRole("tab").click();
    const row = page.getByRole("row").filter({ has: page.getByText(evidence.stock, { exact: true }) });
    await row.getByText(evidence.stock, { exact: true }).click();
    const width = field("width.control");
    if (!await width.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await width.waitFor({ state: "visible", timeout: startupTimeout });
    return { row, width };
  };
  await attempt("stock width edit", async () => {
    const { row, width } = await openStock();
    evidence.originalWidth = Number(await width.inputValue());
    assert.ok(Number.isSafeInteger(evidence.originalWidth) && evidence.originalWidth > 0);
    const shown = value => row.getByRole("cell", { name: new RegExp(`^${value}\\s*×`) });
    await shown(evidence.originalWidth).waitFor({ state: "visible", timeout: startupTimeout });
    await width.fill(String(evidence.originalWidth + 10)); await width.press("Enter");
    await shown(evidence.originalWidth + 10).waitFor({ state: "visible", timeout: startupTimeout });
  });
  await running("after stock edit");
  await attempt("stock width restore", async () => {
    const { row, width } = await openStock();
    assert.equal(Number(await width.inputValue()), evidence.originalWidth + 10);
    await width.fill(String(evidence.originalWidth)); await width.press("Enter");
    await row.getByRole("cell", { name: new RegExp(`^${evidence.originalWidth}\\s*×`) }).waitFor({ state: "visible", timeout: startupTimeout });
  });
  await running("after stock restore");
  evidence.outcome = "passed";
  return evidence;
}
