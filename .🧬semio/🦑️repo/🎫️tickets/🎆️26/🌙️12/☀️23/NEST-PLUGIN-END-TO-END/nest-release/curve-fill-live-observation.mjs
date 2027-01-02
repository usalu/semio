import assert from "node:assert/strict";

export class CurveFillLiveInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "CurveFillLiveInconclusive"; this.evidence = evidence; }
}

/** 🛤️ Observes the real live Curve Fill route without treating preview data as a commit. */
export async function inspectCurveFillLive(page, { startNest, startupTimeout = 90000 } = {}) {
  const evidence = { samples: [], anchors: [] };
  const field = name => page.locator(`[data-ui-node-key="nest-nest2d-inspector.${name}"]:visible`).first();
  const tree = page.getByRole("button", { name: "Artifact", exact: true });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true });
  const runs = page.getByRole("button", { name: "Tool runs", exact: true });
  const select = async id => {
    const copy = page.locator(`[data-ui-node-key="linear:copy:${id}"]:visible`).first();
    if (!await copy.isVisible()) await tree.click();
    await copy.waitFor({ state: "visible", timeout: startupTimeout });
    await copy.locator('[data-slot="tree-label"]').first().click();
    if (!await field("linear-distance.control").isVisible()) await inspection.click();
    await field("linear-distance.control").waitFor({ state: "visible", timeout: startupTimeout });
  };
  const anchors = async label => {
    for (const [id, distance] of [["long-rail#0", 100], ["short-rail#1", 750]]) {
      await select(id);
      const value = Number(await field("linear-distance.control").inputValue());
      assert.equal(value, distance, `${label}: ${id} authored pin`);
      evidence.anchors.push({ label, id, distance: value });
    }
  };
  await page.getByRole("tab", { name: "Layout", exact: true }).first().click();
  await anchors("before");
  await select("short-rail#0");
  const quantity = field("linear-group-Quantity.control");
  await quantity.waitFor({ state: "visible", timeout: startupTimeout });
  assert.equal(await quantity.inputValue(), "3");
  await quantity.fill("1200");
  await quantity.press("Tab");
  assert.equal(await quantity.inputValue(), "1200");
  evidence.ordinaryRun = await startNest(page, /^(Running|Complete, ready to finalize|Finalizing|Finalized)\b/);
  assert.match(evidence.ordinaryRun, /^framework\.toolRun\.\d+$/);
  const status = page.locator(`[data-ui-node-key="${evidence.ordinaryRun}.status"]`);
  if (!await status.isVisible()) await runs.click();
  await status.waitFor({ state: "visible", timeout: startupTimeout });
  const ordinaryBefore = (await status.innerText()).trim();
  evidence.samples.push({ label: "immediately before Fill", status: ordinaryBefore });
  if (!/^Running\b/.test(ordinaryBefore)) throw new CurveFillLiveInconclusive("The ordinary run was not Running at Fill admission", evidence);
  const known = await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').evaluateAll(nodes => nodes.map(n => n.getAttribute("data-ui-node-key")));
  const drawing = page.getByRole("group", { name: "Nesting layout", exact: true }).and(page.locator("[data-drawing-surface]")).first();
  await drawing.waitFor({ state: "visible", timeout: startupTimeout });
  await drawing.focus();
  await page.keyboard.press("f");
  if (!await status.isVisible()) await runs.click();
  try {
    const fresh = await page.waitForFunction(({ known }) => {
      const nodes = [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')];
      const added = nodes.find(node => !known.includes(node.getAttribute("data-ui-node-key")) && /^framework\.toolRun\.\d+\.status$/.test(node.getAttribute("data-ui-node-key") ?? ""));
      return added?.getAttribute("data-ui-node-key") ?? null;
    }, { known }, { timeout: Math.min(startupTimeout, 10000) });
    evidence.newRunStatusKey = await fresh.jsonValue();
  } catch {
    evidence.samples.push({ label: "after Fill request", status: (await status.innerText()).trim() });
    throw new CurveFillLiveInconclusive("No distinct observable Fill run appeared after the command", evidence);
  }
  await anchors("after request");
  throw new CurveFillLiveInconclusive("A new run is not sufficient proof of Fill identity or committed anchored placements; the mounted route exposes no authoritative result witness", evidence);
}
