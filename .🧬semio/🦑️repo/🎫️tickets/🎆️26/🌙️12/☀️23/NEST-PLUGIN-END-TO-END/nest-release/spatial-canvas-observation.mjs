import assert from "node:assert/strict";

export class SpatialCanvasInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "SpatialCanvasInconclusive"; this.evidence = evidence; }
}

/** 🪝️ Replays the live resize and pinned-copy translation through a physical gumball drag. */
export async function inspectSpatialCanvas(page, { startNest, startupTimeout = 90000, compactReplay = false } = {}) {
  const evidence = { samples: [] };
  const inconclusive = why => { throw new SpatialCanvasInconclusive(why, evidence); };
  const button = name => page.getByRole("button", { name, exact: true });
  const control = key => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`).first();
  const inspect = async field => {
    if (!await field.isVisible()) await button("Inspection").click();
    await field.waitFor({ state: "visible", timeout: startupTimeout });
  };
  const set = async (field, value) => {
    await field.fill(value);
    await field.press("Tab");
  };
  await inspect(control("workLimit"));
  const label = "Subset sum (volume)";
  await control("objective").click();
  await page.getByRole("option", { name: label, exact: true }).click();
  await control("objective").filter({ hasText: label }).waitFor({ state: "visible" });
  await set(control("targetVolume"), "500000000");
  await set(control("workLimit"), "1000000");

  const prefix = await startNest(page, /^Running\b/);
  const status = page.locator(`[data-ui-node-key="${prefix}.status"]`);
  evidence.run = prefix;
  const running = async during => {
    if (!await status.isVisible()) await button("Tool runs").click();
    const text = (await status.innerText()).trim();
    evidence.samples.push({ during, text });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) inconclusive(`The run completed ${during}`);
    assert.match(text, /^Running\b/);
  };
  await running("before target resize");

  const target = "Euro pallet 1200 x 800";
  const pallet = page.getByRole("treeitem", { name: target, exact: true }).getByRole("button", { name: target, exact: true });
  if (!await pallet.isVisible()) await button("Artifact").click();
  await pallet.click();
  const width = control("width");
  await inspect(width);
  assert.equal(await width.inputValue(), "1200");
  await set(width, "1800");
  await page.getByRole("row").filter({ hasText: target }).getByRole("cell", { name: /^1800 ×/ }).first()
    .waitFor({ state: "visible" });
  evidence.targetWidth = 1800;

  const name = "carton-large#1";
  const id = "copy:" + name;
  await button(name).click();
  const host = page.locator(".semio-world-3d-host:visible").first();
  const read = async key => JSON.parse(await host.getAttribute(key) || "null");
  const selection = await page.waitForFunction(({ id }) => {
    const element = document.querySelector(".semio-world-3d-host");
    const guest = JSON.parse(element?.getAttribute("data-guest-selection-json") || "{}");
    return guest.selectedIds?.includes(id) && guest.gumballActive;
  }, { id }, { timeout: 5000 }).catch(() => null);
  if (!selection) inconclusive("The authored pinned carton did not acquire an active gumball");
  evidence.copy = id;
  const position = page.getByRole("treeitem", { name: "Position (mm)", exact: true });
  await inspect(position);
  evidence.before = (await position.innerText()).trim();
  assert.match(evidence.before, /600\.0, 0\.0, 0\.0/);
  if (await pallet.isVisible()) await button("Artifact").click();
  if (await button("Close: Parts").isVisible()) await button("Close: Parts").click();
  await running("after target resize and before drag");

  const canvas = host.locator("canvas:visible").first();
  await canvas.waitFor({ state: "visible", timeout: startupTimeout });
  const projection = await page.evaluate(async () => {
    let previous, matches = 0, latest;
    for (let frame = 0; frame < 90; frame++) {
      await new Promise(resolve => requestAnimationFrame(resolve));
      const host = [...document.querySelectorAll(".semio-world-3d-host")]
        .find(node => node.getClientRects().length && node.querySelector("canvas"));
      const element = host?.querySelector("canvas");
      if (!element) continue;
      const { x, y, width, height } = element.getBoundingClientRect();
      const bounds = { x, y, width, height };
      const hits = JSON.parse(host.getAttribute("data-gumball-hits") || "null");
      const sample = JSON.stringify([x, y, width, height].map(Math.round));
      matches = sample === previous && width > 0 && hits?.length ? matches + 1 : 0;
      if (width > 0 && hits?.length) latest = { bounds, hits };
      if (matches >= 12) return latest;
      previous = sample;
    }
    return latest;
  });
  if (!projection) inconclusive("No visible gumball projection after changing the dock layout");
  const { bounds, hits } = projection;
  const handle = hits?.find(item => item.kind === "moveX");
  const origin = hits?.find(item => item.kind === "origin");
  if (!handle || !origin || Math.abs(handle.ndcZ) > 1) inconclusive("No visible horizontal translation handle");
  const dx = handle.sx - origin.sx;
  const dy = handle.sy - origin.sy;
  const length = Math.hypot(dx, dy);
  if (length < 8) inconclusive("The horizontal translation handle is edge-on");
  evidence.projection = { bounds, origin, handle };
  evidence.probes = [];
  let at;
  const probes = [0.6, 0.7, 0.5, 0.8, 0.9, 1, 0.4].flatMap(fraction =>
    [0, -4, 4, -8, 8].map(offset => [
      bounds.x + origin.sx + dx * fraction - dy * offset / length,
      bounds.y + origin.sy + dy * fraction + dx * offset / length,
    ]));
  for (const probe of probes) {
    const point = compactReplay ? probe.map(Math.floor) : probe;
    await page.mouse.move(...point);
    const hit = await page.waitForFunction(() => document.querySelector(".semio-world-3d-host")
      ?.getAttribute("data-gumball-handle-hit") === "moveX", null, { timeout: 100 }).catch(() => null);
    evidence.probes.push({ point: point.map(Math.round), hit: await host.getAttribute("data-gumball-handle-hit") });
    if (hit) { at = point; break; }
  }
  if (!at) inconclusive("The viewport did not confirm the horizontal translation handle");
  evidence.handle = { at, kind: handle.kind };
  const errors = [];
  const reportError = message => {
    if (message.type() === "error") errors.push(message.text().split("\n")[0]);
  };
  page.on("console", reportError);
  try {
    await page.mouse.down();
    const drag = await host.getAttribute("data-gumball-drag-handle");
    const movement = compactReplay ? [15, 7] : [dx * 16 / length, dy * 16 / length];
    if (drag === handle.kind) await page.mouse.move(at[0] + movement[0], at[1] + movement[1], { steps: 5 });
    await page.mouse.up();
    if (drag !== handle.kind) inconclusive("The real pointer press did not begin dragging moveX");
    await running("after physical drag");
    await inspect(position);
    await position.filter({ hasNotText: /600\.0, 0\.0, 0\.0/ }).waitFor({ state: "visible", timeout: 5000 });
    evidence.after = (await position.innerText()).trim();
    assert.ok((await read("data-guest-selection-json"))?.selectedIds?.includes(id));
    assert.deepEqual(errors, [], "Physical drag must not crash the document");
    return evidence;
  } catch (error) {
    if (errors.length) throw new Error(`Physical drag reported browser errors: ${JSON.stringify(errors)}`, { cause: error });
    throw error;
  } finally {
    page.off("console", reportError);
  }
}
