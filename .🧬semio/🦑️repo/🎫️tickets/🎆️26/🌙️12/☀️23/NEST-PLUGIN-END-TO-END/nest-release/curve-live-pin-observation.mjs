import assert from "node:assert/strict";

export class CurveLivePinInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "CurveLivePinInconclusive"; this.evidence = evidence; }
}

/** 📌 Observes a Curve copy's committed pin and the canvas geometry witness during one run. */
export async function inspectCurveLivePin(page, { startNest, startupTimeout = 90000 } = {}) {
  assert.equal(typeof startNest, "function");
  const evidence = { copy: "long-rail#0", samples: [], transitions: [] };
  const tree = page.getByRole("button", { name: "Artifact", exact: true });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true });
  const runs = page.getByRole("button", { name: "Tool runs", exact: true });
  const copy = page.locator('[data-ui-node-key="linear:copy:long-rail#0"]:visible').first();
  const field = name => page.locator(`[data-ui-node-key="nest-nest2d-inspector.${name}"]:visible`).first();
  const surface = page.locator('[data-drawing-surface]:visible').filter({ has: page.locator("canvas") }).first();
  const select = async () => {
    if (!await copy.isVisible()) await tree.click();
    await copy.waitFor({ state: "visible", timeout: startupTimeout });
    await copy.locator('[data-slot="tree-label"]').first().click();
    if (!await field("linear-distance.control").isVisible()) await inspection.click();
    await field("linear-distance.control").waitFor({ state: "visible", timeout: startupTimeout });
  };
  await page.getByRole("tab", { name: "Layout", exact: true }).first().click();
  await select();
  assert.equal(Number(await field("linear-distance.control").inputValue()), 100, "The authored copy must start pinned at 100 mm");
  await tree.click();
  const short = page.locator('[data-ui-node-key="linear:copy:short-rail#0"]:visible').first();
  await short.locator('[data-slot="tree-label"]').first().click();
  await inspection.click();
  const quantity = field("linear-group-Quantity.control");
  await quantity.waitFor({ state: "visible", timeout: startupTimeout });
  assert.equal(await quantity.inputValue(), "3");
  await quantity.fill("1200"); await quantity.press("Tab");
  await select();
  assert.equal(Number(await field("linear-distance.control").inputValue()), 100, "The workload edit must preserve the authored pin");
  await tree.click();
  await short.locator('[data-slot="tree-label"]').first().click();
  await inspection.click();
  assert.equal(await quantity.inputValue(), "1200", "The sustained workload must survive reselection");
  evidence.shortRailQuantity = 1200;
  evidence.run = await startNest(page, /^(Running|Complete, ready to finalize|Finalizing|Finalized)\b/);
  assert.match(evidence.run, /^framework\.toolRun\.\d+$/);
  const status = page.locator(`[data-ui-node-key="${evidence.run}.status"]`);
  const running = async label => {
    if (!await status.isVisible()) await runs.click();
    await status.waitFor({ state: "visible", timeout: startupTimeout });
    const text = (await status.innerText()).trim();
    evidence.samples.push({ label, status: text, at: new Date().toISOString() });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new CurveLivePinInconclusive(`${label}: the run finished`, evidence);
    assert.match(text, /^Running\b/, `${label}: the same run must be Running`);
  };
  const witness = async () => {
    await surface.waitFor({ state: "visible", timeout: startupTimeout });
    const token = await surface.getAttribute("data-canvas-hover-geometry");
    if (!/^[0-9a-f]{64}$/.test(token ?? "")) throw new CurveLivePinInconclusive("The canvas did not expose a Curve geometry witness", evidence);
    return token;
  };
  const transition = async (action, pinned) => {
    await running(`before ${action}`);
    await select();
    const before = await witness();
    const prior = await field("linear-distance.control").inputValue();
    const label = action === "pin" ? "Pin at displayed position" : "Unpin";
    const button = field(action).getByText(label, { exact: true });
    try {
      await button.waitFor({ state: "visible", timeout: startupTimeout });
      await button.click();
      await page.waitForFunction(({ pinned }) => {
        const value = document.querySelector('[data-ui-node-key="nest-nest2d-inspector.linear-distance.control"]')?.value;
        return pinned ? value !== undefined && value.trim() !== "" && Number.isFinite(Number(value)) : value === "";
      }, { pinned }, { timeout: startupTimeout });
      await page.waitForFunction(({ before }) => {
        const token = document.querySelector('[data-drawing-surface]')?.getAttribute("data-canvas-hover-geometry");
        return /^[0-9a-f]{64}$/.test(token ?? "") && token !== before;
      }, { before }, { timeout: startupTimeout });
    } catch (error) { await running(`${action} interrupted`); throw error; }
    const after = await witness();
    const projected = await field("linear-state").innerText();
    const value = await field("linear-distance.control").inputValue();
    await tree.click();
    await select();
    assert.equal(await field("linear-distance.control").inputValue(), value, `${action} must survive inspector remount`);
    evidence.transitions.push({ action, prior, value, projected, before, after });
    await running(`after ${action}`);
  };
  await transition("unpin", false);
  await transition("pin", true);
  await transition("unpin", false);
  await transition("pin", true);
  evidence.outcome = "passed";
  return evidence;
}
