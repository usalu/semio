import assert from "node:assert/strict";

export class SubsetSumInconclusive extends Error {
  constructor(message, evidence) {
    super(message);
    this.name = "SubsetSumInconclusive";
    this.evidence = evidence;
  }
}

/** 🧮️ Exercises the authored 3D subset objective through the inspector and resident report. */
export async function inspectSubsetSum(page, { startNest, startupTimeout = 90000, liveTarget = false } = {}) {
  assert.equal(typeof startNest, "function");
  const field = key => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`).first();
  const objective = field("objective"), target = field("targetVolume");
  const toolRuns = page.getByRole("button", { name: "Tool runs", exact: true });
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
    if (await objective.isVisible()) {
      await toolRuns.click();
      await objective.waitFor({ state: "hidden", timeout: startupTimeout });
    }
    await openInspection();
  };
  const expectSetting = async (key, value) => {
    await page.waitForFunction(({ key, value }) =>
      document.querySelector(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`)?.value === value,
    { key, value }, { timeout: startupTimeout });
  };
  const setSetting = async (key, value) => {
    const input = field(key);
    await input.fill(value);
    await input.press("Tab");
    await expectSetting(key, value);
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
  const configured = { workLimit: "1000000", stallRounds: "10000", searchLanes: "2", seed: "29" };
  if (liveTarget) {
    for (const [key, value] of Object.entries(configured)) await setSetting(key, value);
    await remount();
    for (const [key, value] of Object.entries(configured)) await expectSetting(key, value);
  }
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
  const runStatusKey = `${prefix}.status`;
  const evidence = { automaticTarget: automatic, explicitTarget: explicit, runStatusKey };
  const status = page.locator(`[data-ui-node-key="${runStatusKey}"]`);
  const requireRunning = async phase => {
    if (!await status.isVisible()) await toolRuns.click();
    await status.waitFor({ state: "visible", timeout: startupTimeout });
    const text = (await status.innerText()).trim();
    evidence.samples.push({ phase, status: text });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new SubsetSumInconclusive(`The run completed ${phase}`, evidence);
    assert.match(text, /^Running\b/, `The same SubsetSum run must remain Running ${phase}`);
  };
  const waitReport = async expected => {
    const targetPattern = new RegExp(`/\\s*${expected}(?:\\.0+)?\\s*mm³`);
    const value = page.getByRole("row").filter({ hasText: "Best packed volume / target" }).filter({ hasText: targetPattern }).first();
    await value.waitFor({ state: "visible", timeout: startupTimeout });
    if (liveTarget) {
      await page.getByRole("row").filter({ hasText: "Live placed copies" }).first()
        .waitFor({ state: "visible", timeout: startupTimeout });
      await page.waitForFunction(({ expected, minimumPinnedVolume }) => [...document.querySelectorAll("tr, [role=row]")].some(row => {
        if (!row.getClientRects().length || !row.textContent?.includes("Best packed volume / target")) return false;
        const figures = row.textContent.match(/([0-9]+(?:\.[0-9]+)?)\s*\/\s*([0-9]+(?:\.[0-9]+)?)\s*mm³/);
        return figures && Number(figures[2]) === expected && Number(figures[1]) >= minimumPinnedVolume
          && Number(figures[1]) <= expected;
      }), { expected, minimumPinnedVolume: 4 * 600 * 400 * 300 }, { timeout: startupTimeout });
    }
    return (await value.innerText()).replace(/\s+/g, " ").trim();
  };
  if (liveTarget) {
    evidence.configured = configured;
    evidence.samples = [];
    await requireRunning("before reading the first live report");
  }
  try {
    evidence.report = await waitReport(explicit);
  } catch (error) {
    if (liveTarget) await requireRunning("while waiting for the first live report");
    throw error;
  }
  if (!liveTarget) return evidence;

  await requireRunning("before retarget");
  await openInspection();
  const replacement = 425000000;
  await setSetting("targetVolume", String(replacement));
  await setSetting("seed", "31");
  await requireRunning("after committing the target and seed");
  try {
    evidence.updatedReport = await waitReport(replacement);
  } catch (error) {
    await requireRunning("while waiting for the revised report");
    throw error;
  }
  await requireRunning("after the revised report");
  await openInspection();
  assert.equal(await waitTarget(replacement), replacement);
  await expectSetting("seed", "31");
  evidence.updatedTarget = replacement;
  evidence.updatedSeed = "31";
  const budget = { workLimit: "900000", stallRounds: "8500" };
  for (const [key, value] of Object.entries(budget)) await setSetting(key, value);
  await remount();
  for (const [key, value] of Object.entries(budget)) await expectSetting(key, value);
  evidence.updatedBudget = budget;
  await requireRunning("after retuning the search budget");
  await waitReport(replacement);
  return evidence;
}
