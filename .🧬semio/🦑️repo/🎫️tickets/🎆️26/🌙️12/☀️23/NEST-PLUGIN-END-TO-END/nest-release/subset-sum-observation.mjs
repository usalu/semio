import assert from "node:assert/strict";

/** 🧮️ Exercises the authored 3D subset objective through the inspector and resident report. */
export async function inspectSubsetSum(page, { startNest, startupTimeout = 90000 } = {}) {
  assert.equal(typeof startNest, "function");
  const field = key => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`).first();
  const objective = field("objective"), target = field("targetVolume");
  const openInspection = async () => {
    if (!await objective.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await objective.waitFor({ state: "visible", timeout: startupTimeout });
    await target.waitFor({ state: "visible", timeout: startupTimeout });
  };
  const expectObjective = async (value, label) => {
    await page.waitForFunction(({ value, label }) => {
      const node = document.querySelector('[data-ui-node-key="nest-nest3d-inspector.objective.control"]');
      return node instanceof HTMLSelectElement ? node.value === value : !!node && (node.getAttribute("data-value") === value || node.textContent?.trim() === label);
    }, { value, label }, { timeout: startupTimeout });
  };
  const selectObjective = async (value, label) => {
    await openInspection();
    if (await objective.evaluate(node => node instanceof HTMLSelectElement)) await objective.selectOption(value);
    else { await objective.click(); await page.getByRole("option", { name: label, exact: true }).click(); }
    await expectObjective(value, label);
  };
  const waitTarget = async expected => {
    await page.waitForFunction(({ expected }) => {
      const node = document.querySelector('[data-ui-node-key="nest-nest3d-inspector.targetVolume.control"]');
      if (!(node instanceof HTMLInputElement) || !node.value.trim()) return false;
      const value = Number(node.value);
      return Number.isFinite(value) && value > 0 && (expected === null || value === expected);
    }, { expected }, { timeout: startupTimeout });
    return Number(await target.inputValue());
  };
  const remount = async () => {
    const runs = page.getByRole("button", { name: "Tool runs", exact: true });
    if (await objective.isVisible()) {
      await runs.click();
      await objective.waitFor({ state: "hidden", timeout: startupTimeout });
    }
    await openInspection();
  };
  await openInspection();
  assert.equal((await target.inputValue()).trim(), "", "Mixed Carton Pallet must begin with no target volume");
  await selectObjective("subsetSum", "Subset sum (volume)");
  const automatic = await waitTarget(null);
  await remount();
  await expectObjective("subsetSum", "Subset sum (volume)");
  assert.equal(await waitTarget(automatic), automatic, "Automatically chosen target must survive inspector remount");
  const explicit = automatic === 500000000 ? 600000000 : 500000000;
  await target.fill(String(explicit));
  await target.press("Tab");
  await remount();
  assert.equal(await waitTarget(explicit), explicit, "Explicit target must be committed to the document");
  await selectObjective("minimiseExtent", "Lowest height");
  await remount();
  await expectObjective("minimiseExtent", "Lowest height");
  assert.equal(await waitTarget(explicit), explicit, "Changing objective must preserve the target");
  await selectObjective("subsetSum", "Subset sum (volume)");
  await remount();
  await expectObjective("subsetSum", "Subset sum (volume)");
  assert.equal(await waitTarget(explicit), explicit, "Returning to SubsetSum must preserve the explicit target");
  const prefix = await startNest(page, /^(Running|Complete, ready to finalize|Finalizing)\b/, async () => {
    const group = page.locator('[data-ui-node-key="framework.toolRun.ready"]').first();
    await group.waitFor({ state: "visible", timeout: startupTimeout });
    const label = [await group.getAttribute("aria-label"), await group.getAttribute("title"), await group.innerText()].filter(Boolean).join(" ");
    assert.match(label, /\bnest\b/i, "The ready registered tool must be Nest");
  });
  assert.match(prefix, /^framework\.toolRun\.\d+$/);
  const report = page.locator('[data-slot="mode-dock-tab"][data-window-id="nest3d-report"]').first();
  const reportTab = report.getByRole("tab");
  if (await reportTab.getAttribute("aria-selected") !== "true") await reportTab.click();
  const row = page.getByRole("row").filter({ hasText: "Best packed volume / target" }).first();
  await row.waitFor({ state: "visible", timeout: startupTimeout });
  const reportText = (await row.innerText()).replace(/\s+/g, " ").trim();
  const match = reportText.match(/\/\s*([0-9]+(?:\.[0-9]+)?)\s*mm³/);
  assert.ok(match, "The live SubsetSum report must contain its target");
  assert.equal(Number(match[1]), explicit, "The running resident must report the committed SubsetSum target");
  return { automaticTarget: automatic, explicitTarget: explicit, runStatusKey: `${prefix}.status`, report: reportText };
}
