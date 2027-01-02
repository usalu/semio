import assert from "node:assert/strict";

export class ContourTargetInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "ContourTargetInconclusive"; this.evidence = evidence; }
}

export function evaluateContourTarget(samples) {
  if (samples.length !== 3) return { outcome: "inconclusive", reason: "Three checkpoints are required" };
  const run = samples[0].run;
  if (!/^framework\.toolRun\.\d+$/.test(run)) return { outcome: "inconclusive", reason: "Missing run identity" };
  let baseline;
  for (const [index, sample] of samples.entries()) {
    if (sample.run !== run || !/^Running\b/.test(sample.status) || sample.selected !== "true" || sample.label !== "Vegetable-tanned side" || sample.anchor !== "1" || Number(sample.x) !== [150, 151, 150][index] || Number(sample.y) !== 120)
      return { outcome: "inconclusive", reason: `Invalid identity, run or coordinate at checkpoint ${index}` };
    let outline;
    try { outline = JSON.parse(sample.outline); } catch { return { outcome: "inconclusive", reason: `Outline JSON unavailable at checkpoint ${index}` }; }
    if (!outline?.Contour || !Array.isArray(outline.Contour.segments) || outline.Contour.segments.length !== 15 || !outline.Contour.segments.some(segment => segment.Cubic) || JSON.stringify(outline.Contour.start) !== JSON.stringify([[150, 120], [151, 120], [150, 120]][index]))
      return { outcome: "inconclusive", reason: `Invalid persisted outline at checkpoint ${index}` };
    outline.Contour.start = [150, 120];
    const control = outline.Contour.segments[0]?.Cubic?.control1;
    if (!Array.isArray(control) || control.length !== 2 || !control.every(Number.isFinite)) return { outcome: "inconclusive", reason: `Missing outgoing control at checkpoint ${index}` };
    if (index === 1) control[0] -= 1;
    const normalized = JSON.stringify(outline);
    if (baseline && normalized !== baseline) return { outcome: "inconclusive", reason: `Outline changed beyond the anchor at checkpoint ${index}` };
    baseline = normalized;
  }
  return { outcome: "passed" };
}

/** 🐄 Observe a stock contour edit and restoration at running checkpoints. */
export async function inspectLiveContourTarget(page, { startNest, startupTimeout = 90000 } = {}) {
  const evidence = { target: "stock:hide", samples: [] };
  const stop = message => { throw new ContourTargetInconclusive(message, evidence); };
  const button = name => page.getByRole("button", { name, exact: true });
  const field = name => page.locator(`[data-ui-node-key="nest-nest2d-inspector.${name}.control"]`).first();
  const stock = page.locator('[data-ui-node-key="stock:hide"]').first();
  const prefix = await startNest(page, /^Running\b/);
  assert.match(prefix, /^framework\.toolRun\.\d+$/); evidence.run = prefix;
  const status = page.locator(`[data-ui-node-key="${prefix}.status"]`);
  const running = async phase => {
    if (!await status.isVisible()) await button("Tool runs").click();
    if (!await status.isVisible()) stop(`Run status unavailable ${phase}`);
    const text = (await status.innerText()).trim();
    const runningKeys = await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]:visible').filter({ hasText: /^Running\b/ }).evaluateAll(nodes => nodes.map(node => node.getAttribute("data-ui-node-key")));
    evidence.statuses ??= []; evidence.statuses.push({ phase, text, runningKeys });
    if (!/^Running\b/.test(text) || runningKeys.length !== 1 || runningKeys[0] !== `${prefix}.status`) stop(`Expected one unchanged Running run ${phase}`);
    return text;
  };
  const select = async () => {
    if (!await stock.isVisible()) await button("Artifact").click();
    await stock.waitFor({ state: "visible", timeout: startupTimeout });
    await stock.locator('[data-slot="tree-label"]').first().click();
    await page.waitForFunction(() => document.querySelector('[data-ui-node-key="stock:hide"]')?.getAttribute("aria-selected") === "true", undefined, { timeout: 5000 }).catch(() => {});
    const selected = await stock.getAttribute("aria-selected");
    if (!await field("contourAnchor").isVisible()) await button("Inspection").click();
    return selected;
  };
  const capture = async (phase, expected) => {
    await running(`before ${phase}`); const selected = await select();
    if (expected !== undefined) await page.waitForFunction(expectedX => {
      const x = document.querySelector('[data-ui-node-key="nest-nest2d-inspector.contourAnchorX.control"]');
      const outline = document.querySelector('[data-ui-node-key="nest-nest2d-inspector.outline.control"]');
      if (!x || Number(x.value) !== expectedX) return false;
      if (!outline) return true;
      try { return JSON.parse(outline.value).Contour.start[0] === expectedX; } catch { return true; }
    }, expected, { timeout: 5000 }).catch(() => {});
    const value = async name => await field(name).isVisible() ? await field(name).inputValue() : null;
    const sample = { run: prefix, selected, label: await value("label"), anchor: await value("contourAnchor"), x: await value("contourAnchorX"), y: await value("contourAnchorY"), outline: await value("outline") };
    sample.status = await running(`after ${phase}`); evidence.samples.push(sample);
    return sample;
  };
  const before = await capture("initial selection");
  if (before.selected !== "true" || before.label !== "Vegetable-tanned side" || before.anchor !== "1" || Number(before.x) !== 150 || Number(before.y) !== 120) stop("The expected stock and first anchor are unavailable");
  let edited = false;
  try {
    await select(); await field("contourAnchorX").fill("151"); edited = true; await field("contourAnchorX").press("Tab");
    await capture("edited reselect", 151);
  } finally {
    if (edited) { await select(); await field("contourAnchorX").fill("150"); await field("contourAnchorX").press("Tab"); }
  }
  await capture("restored reselect", 150);
  const result = evaluateContourTarget(evidence.samples);
  if (result.outcome !== "passed") stop(result.reason);
  evidence.outcome = "passed"; return evidence;
}
