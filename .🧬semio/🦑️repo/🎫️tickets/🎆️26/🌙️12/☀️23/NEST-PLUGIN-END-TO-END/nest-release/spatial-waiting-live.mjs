import assert from "node:assert/strict";
import { inspectSpatialWaitingDrag } from "./spatial-waiting-drag.mjs";

export class SpatialWaitingInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "SpatialWaitingInconclusive"; this.evidence = evidence; }
}

/** 🎯 Physically select a staged copy and reserve and release it during one run. */
export async function inspectSpatialWaiting(page, { startNest, startupTimeout = 90000, drag = false } = {}) {
  const evidence = { samples: [], probes: [] };
  const stop = message => { throw new SpatialWaitingInconclusive(message, evidence); };
  const button = name => page.getByRole("button", { name, exact: true });
  const control = key => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`).first();
  if (!await control("workLimit").isVisible()) await button("Inspection").click();
  await control("workLimit").waitFor({ state: "visible", timeout: startupTimeout });
  await control("objective").click();
  await page.getByRole("option", { name: "Subset sum (volume)", exact: true }).click();
  for (const [key, value] of [["targetVolume", "500000000"], ["workLimit", "1000000"]]) {
    await control(key).fill(value); await control(key).press("Tab");
  }
  const prefix = await startNest(page, /^Running\b/);
  assert.match(prefix, /^framework\.toolRun\.\d+$/);
  evidence.run = prefix;
  const status = page.locator(`[data-ui-node-key="${prefix}.status"]`);
  const running = async phase => {
    if (!await status.isVisible()) await button("Tool runs").click();
    const text = (await status.innerText()).trim();
    evidence.samples.push({ phase, text });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) stop(`The run finished ${phase}`);
    assert.match(text, /^Running\b/, `The same run must be Running ${phase}`);
  };
  await running("before physical hover");
  const host = page.locator(".semio-world-3d-host:visible").first();
  const canvas = host.locator("canvas:visible").first();
  await canvas.waitFor({ state: "visible", timeout: startupTimeout });
  if (await button("Close: Parts").isVisible()) await button("Close: Parts").click();
  const read = async key => JSON.parse(await host.getAttribute(key) || "null");
  const box = await canvas.boundingBox();
  if (!box) stop("The world canvas has no visible bounds");
  const state = page.locator('[data-ui-node-key="nest-nest3d-inspector.state"]').first();
  const seen = new Set();
  let chosen;
  for (let y = .12; y <= .9 && !chosen; y += .04) for (let x = .08; x <= .92 && !chosen; x += .04) {
    const bounds = await canvas.boundingBox();
    if (!bounds) stop("The world canvas disappeared during the scan");
    const point = [bounds.x + bounds.width * x, bounds.y + bounds.height * y];
    const unobstructed = await host.evaluate((element, p) => {
      const hit = document.elementFromPoint(p[0], p[1]);
      return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-surface-control],[data-canvas-outline]");
    }, point);
    if (!unobstructed) continue;
    await page.mouse.move(...point);
    await page.waitForTimeout(30);
    const painted = await read("data-selection-json");
    const id = painted?.hoverTarget?.id;
    if (!/^copy:.+#\d+$/.test(id || "") || seen.has(id)) continue;
    const snapshot = async () => ({
      geometry: (await read("data-instances-json"))?.filter(row => row.id === id && row.interactionId === id && row.meshId?.startsWith("part:")),
      hover: (await read("data-selection-json"))?.hoverTarget ?? null,
      handle: await host.getAttribute("data-gumball-handle-hit"),
    });
    const before = await snapshot();
    if (!before.geometry?.some(row => Array.isArray(row.position) && row.position[1] < 0)) continue;
    const guestBefore = await read("data-guest-selection-json");
    const probe = { id, point, before, guestBefore };
    evidence.probes.push(probe);
    if (guestBefore?.selectedIds?.includes(id)) { probe.skipped = "copy was already selected"; continue; }
    if (before.hover?.id !== id || before.handle) { probe.skipped = "hover changed or gumball occluded the target"; continue; }
    await page.mouse.click(...point);
    probe.afterClick = await snapshot();
    const selected = await page.waitForFunction(({ id }) => {
      const host = [...document.querySelectorAll(".semio-world-3d-host")].find(e => e.getClientRects().length);
      return JSON.parse(host?.getAttribute("data-guest-selection-json") || "{}").selectedIds?.includes(id);
    }, { id }, { timeout: 1000 }).catch(() => null);
    if (!selected) {
      probe.afterWait = await snapshot();
      const stable = sample => sample.hover?.id === id && !sample.handle && JSON.stringify(sample.geometry) === JSON.stringify(before.geometry);
      if (!stable(probe.afterClick) || !stable(probe.afterWait)) { probe.skipped = "geometry, hover, or gumball changed during click"; continue; }
      await running("after unsuccessful physical click");
      assert.fail("Physical click failed to select persistently hovered staging geometry " + id + ": " + JSON.stringify(probe));
    }
    seen.add(id);
    probe.selected = { painted: await read("data-selection-json"), guest: await read("data-guest-selection-json") };
    assert.ok(probe.selected.painted?.selectedIds?.includes(id));
    if (!await state.isVisible()) await button("Inspection").click();
    await state.waitFor({ state: "visible", timeout: startupTimeout });
    probe.state = (await state.innerText()).trim();
    if (/waiting for a place/i.test(probe.state)) chosen = probe;
  }
  if (!chosen) stop("No physically selected visible copy had committed Waiting state");
  evidence.copy = chosen.id;
  await running("after selecting waiting geometry");
  const change = async (action, expected) => {
    if (!await state.isVisible()) await button("Inspection").click();
    const row = page.locator(`[data-ui-node-key="nest-nest3d-inspector.${action}"]`).first();
    if (await row.isVisible()) await row.getByText(action === "pin" ? "Pin" : "Unpin", { exact: true }).click();
    else { await page.getByRole("tab", { name: "Layout", exact: true }).focus(); await page.keyboard.press(action === "pin" ? "p" : "u"); }
    await state.filter({ hasText: expected }).waitFor({ state: "visible", timeout: 5000 });
    const selection = await read("data-guest-selection-json");
    assert.ok(selection?.selectedIds?.includes(chosen.id), `Selection changed during ${action}`);
    return (await state.innerText()).trim();
  };
  evidence.reserved = await change("pin", /waiting · pinned/i);
  await running("after reserve");
  evidence.waiting = await change("unpin", /waiting for a place/i);
  await running("after release");
  if (drag) evidence.drag = await inspectSpatialWaitingDrag(page, { id: chosen.id, running, record: details => { evidence.drag = details; }, stop: (message, details) => { evidence.drag = details; stop(message); } });
  evidence.outcome = "passed";
  return evidence;
}
