import assert from "node:assert/strict";

/** 🫳 Physically move a selected waiting copy while the live solver holds it. */
export async function inspectSpatialWaitingDrag(page, { id, running, stop, record = () => {}, timeout = 5000 }) {
  const evidence = { id, probes: [] };
  record(evidence);
  const host = page.locator(".semio-world-3d-host:visible").first();
  const canvas = host.locator("canvas:visible").first();
  const read = async key => JSON.parse(await host.getAttribute(key) || "null");
  const body = async () => (await read("data-instances-json"))?.find(row => row.id === id && row.interactionId === id && row.meshId?.startsWith("part:"));
  const selected = await read("data-guest-selection-json");
  assert.ok(selected?.selectedIds?.includes(id), "The waiting copy must remain selected before its drag");
  evidence.before = await body();
  if (!evidence.before?.position || evidence.before.position[1] >= 0) stop("The selected copy is no longer visible in the staging row", evidence);
  const projection = await page.evaluate(async () => {
    let previous, matches = 0, latest;
    for (let frame = 0; frame < 90; frame++) {
      await new Promise(resolve => requestAnimationFrame(resolve));
      const host = [...document.querySelectorAll(".semio-world-3d-host")].find(node => node.getClientRects().length && node.querySelector("canvas"));
      const canvas = host?.querySelector("canvas");
      if (!canvas) continue;
      const { x, y, width, height } = canvas.getBoundingClientRect();
      const hits = JSON.parse(host.getAttribute("data-gumball-hits") || "null");
      const sample = JSON.stringify([x, y, width, height].map(Math.round));
      matches = sample === previous && width > 0 && hits?.length ? matches + 1 : 0;
      if (width > 0 && hits?.length) latest = { bounds: { x, y, width, height }, hits };
      if (matches >= 12) return latest;
      previous = sample;
    }
    return latest;
  });
  if (!projection) stop("No visible waiting-copy gumball projection", evidence);
  const handle = projection.hits.find(item => item.kind === "moveX");
  const origin = projection.hits.find(item => item.kind === "origin");
  if (!handle || !origin || Math.abs(handle.ndcZ) > 1) stop("No visible waiting-copy X handle", evidence);
  const dx = handle.sx - origin.sx, dy = handle.sy - origin.sy, length = Math.hypot(dx, dy);
  if (length < 8) stop("The waiting-copy X handle is edge-on", evidence);
  evidence.projection = projection;
  let at;
  for (const fraction of [.6, .7, .5, .8, .9, 1, .4]) {
    for (const offset of [0, -4, 4, -8, 8]) {
      const point = [projection.bounds.x + origin.sx + dx * fraction - dy * offset / length, projection.bounds.y + origin.sy + dy * fraction + dx * offset / length];
      await page.mouse.move(...point);
      await page.waitForFunction(() => [...document.querySelectorAll(".semio-world-3d-host")].find(node => node.getClientRects().length)?.getAttribute("data-gumball-handle-hit") === "moveX", null, { timeout: 100 }).catch(() => null);
      const hit = await host.getAttribute("data-gumball-handle-hit");
      evidence.probes.push({ point, hit });
      if (hit === "moveX") { at = point; break; }
    }
    if (at) break;
  }
  if (!at) stop("The physical pointer could not acquire the waiting-copy X handle", evidence);
  evidence.handle = { at, kind: "moveX" };
  await running("before waiting drag");
  let down = false;
  try {
    await page.mouse.down(); down = true;
    evidence.dragHandle = await host.getAttribute("data-gumball-drag-handle");
    if (evidence.dragHandle !== "moveX") stop("The physical press did not begin the X drag", evidence);
    await page.mouse.move(at[0] + dx * 35 / length, at[1] + dy * 35 / length, { steps: 6 });
    const moved = await page.waitForFunction(({ id, position }) => {
      const node = [...document.querySelectorAll(".semio-world-3d-host")].find(element => element.getClientRects().length);
      const row = JSON.parse(node?.getAttribute("data-instances-json") || "[]").find(item => item.id === id && item.interactionId === id && item.meshId?.startsWith("part:"));
      return row?.position?.[0] - position[0] > 1e-5;
    }, { id, position: evidence.before.position }, { timeout }).catch(() => null);
    evidence.held = await body();
    evidence.selectionHeld = await read("data-guest-selection-json");
    evidence.heldHandle = await host.getAttribute("data-gumball-drag-handle");
    if (evidence.heldHandle !== "moveX") stop("The X handle did not remain active while the copy moved", evidence);
    if (!moved) stop("The held waiting-copy geometry did not visibly move", evidence);
    assert.ok(evidence.selectionHeld?.selectedIds?.includes(id), "The moved geometry must retain its selected identity");
    await running("during waiting drag");
  } finally {
    if (down) await page.mouse.up();
  }
  evidence.releasedHandle = await host.getAttribute("data-gumball-drag-handle");
  if (evidence.releasedHandle) stop("The gumball drag remained active after release", evidence);
  await running("after waiting drag release");
  const state = page.locator('[data-ui-node-key="nest-nest3d-inspector.state"]').first();
  if (!await state.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await state.waitFor({ state: "visible", timeout });
  evidence.afterState = (await state.innerText()).trim();
  evidence.after = await body();
  if (!/waiting for a place/i.test(evidence.afterState)) stop("The copy did not remain waiting after release outside the target", evidence);
  if (!evidence.after?.position || evidence.after.position[1] >= 0) stop("The waiting copy did not return to the staging row", evidence);
  evidence.outcome = "passed";
  return evidence;
}
