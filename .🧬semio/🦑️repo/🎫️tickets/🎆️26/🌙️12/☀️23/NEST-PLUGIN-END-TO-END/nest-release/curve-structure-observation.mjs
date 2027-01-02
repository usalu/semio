import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parseCurve } from "./curve-observation.mjs";

export class CurveStructureInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "CurveStructureInconclusive"; this.evidence = evidence; }
}

/** 🛤️ Exercises structural target editing against a single running Curve solve. */
export async function inspectCurveStructure(page, { startupTimeout = 90000, startNest } = {}) {
  assert.equal(typeof startNest, "function");
  const fixture = JSON.parse(readFileSync(new URL("./curve-structure-fixture.json", import.meta.url), "utf8"));
  const evidence = { samples: [], pins: {} };
  const artifact = page.getByRole("button", { name: "Artifact", exact: true });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true });
  const target = page.locator('[data-ui-node-key="linear:target"]:visible').first();
  const copy = id => page.locator(`[data-ui-node-key="linear:copy:${id}"]:visible`).first();
  const field = page.locator('[data-ui-node-key="nest-nest2d-inspector.linearCurve.control"]:visible').first();
  const select = async node => {
    if (!await node.isVisible()) await artifact.click();
    await node.waitFor({ state: "visible", timeout: startupTimeout });
    await node.locator('[data-slot="tree-label"]').first().click();
    if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
  };
  const pin = async id => {
    await select(copy(id));
    const input = page.locator('[data-ui-node-key="nest-nest2d-inspector.linear-distance.control"]:visible').first();
    await input.waitFor({ state: "visible", timeout: startupTimeout });
    return Number(await input.inputValue());
  };
  const showTarget = async () => { await select(target); await field.waitFor({ state: "visible", timeout: startupTimeout }); };
  await page.getByRole("tab", { name: "Layout", exact: true }).first().click();
  await select(copy("short-rail#0"));
  const quantity = page.locator('[data-ui-node-key="nest-nest2d-inspector.linear-group-Quantity.control"]:visible').first();
  await quantity.waitFor({ state: "visible", timeout: startupTimeout });
  assert.equal(await quantity.inputValue(), "3");
  await quantity.fill("1200"); await quantity.press("Tab");
  for (const [id, value] of Object.entries(fixture.pins)) assert.equal(await pin(id), value, `${id} must begin pinned`);
  await showTarget();
  assert.deepEqual(parseCurve(await field.inputValue()), fixture.original);
  evidence.run = await startNest(page, /^(Running|Complete, ready to finalize|Finalizing|Finalized)\b/);
  const status = page.locator(`[data-ui-node-key="${evidence.run}.status"]`);
  const running = async label => {
    if (!await status.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
    await status.waitFor({ state: "visible", timeout: startupTimeout });
    const text = (await status.innerText()).trim();
    evidence.samples.push({ label, status: text, at: new Date().toISOString() });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new CurveStructureInconclusive(`${label}: solve finished`, evidence);
    assert.match(text, /^Running\b/, `${label}: same solve must remain Running`);
  };
  const commit = async points => {
    await showTarget();
    await field.fill(points.map(point => point.join(",")).join(";"));
    await field.press("Enter");
    await select(copy("long-rail#0"));
    await showTarget();
    assert.deepEqual(parseCurve(await field.inputValue()), points, "Target edit must survive reselection");
  };
  await running("before insertion");
  try { await commit(fixture.inserted); } catch (error) { await running("insertion interrupted"); throw error; }
  await running("after insertion");
  for (const [id, value] of Object.entries(fixture.pins)) {
    evidence.pins[id] = await pin(id);
    assert.equal(evidence.pins[id], value, `${id} pin must survive insertion`);
  }
  await running("after pin checks");
  try { await commit(fixture.original); } catch (error) { await running("restoration interrupted"); throw error; }
  await running("after restoration");
  evidence.original = fixture.original; evidence.inserted = fixture.inserted; evidence.outcome = "passed";
  return evidence;
}
