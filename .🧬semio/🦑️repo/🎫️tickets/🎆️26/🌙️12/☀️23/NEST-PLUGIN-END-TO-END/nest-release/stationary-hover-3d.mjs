import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";

/** 🎯️ Projects the moving far-end cage bars; physical hover remains the hit oracle. */
export function stationaryPalletCandidates(snapshot, THREE) {
  const { box, camera, instances } = snapshot;
  if (!box || camera?.projection !== "perspective" || !Number.isFinite(camera.fov)) return [];
  const bars = (instances || []).filter(row => row.interactionId === "container:euro-pallet" && row.meshId === "nest:unit");
  const world = (bar, x, y, z) => new THREE.Vector3(x * bar.scale[0], y * bar.scale[1], z * bar.scale[2])
    .applyQuaternion(new THREE.Quaternion().fromArray(bar.rotation || [0, 0, 0, 1])).add(new THREE.Vector3().fromArray(bar.position));
  const ends = bars.map(bar => {
    const axis = bar.scale.indexOf(Math.max(...bar.scale));
    const a = [.5,.5,.5], b = [.5,.5,.5];
    a[axis] = 0; b[axis] = 1;
    return { bar, a: world(bar, ...a), b: world(bar, ...b) };
  });
  const maximum = Math.max(...ends.flatMap(({a,b}) => [a.x, b.x]));
  const view = new THREE.PerspectiveCamera(camera.fov, box.width / box.height, .001, 100000);
  view.position.fromArray(camera.position); view.up.fromArray(camera.up || [0,0,1]);
  view.zoom = camera.zoom || 1; view.lookAt(new THREE.Vector3().fromArray(camera.target));
  view.updateMatrixWorld(); view.updateProjectionMatrix();
  const points = [];
  for (const {bar, a, b} of ends) {
    if (Math.abs(a.x - maximum) > .02 || Math.abs(b.x - maximum) > .02) continue;
    for (const t of [.25, .5, .75]) {
      const p = a.clone().lerp(b, t).project(view);
      if (Math.abs(p.x) > 1 || Math.abs(p.y) > 1 || Math.abs(p.z) > 1) continue;
      const x = box.x + (p.x + 1) * box.width / 2, y = box.y + (1 - p.y) * box.height / 2;
      for (const [dx,dy] of [[0,0],[-1,0],[1,0],[0,-1],[0,1]]) points.push({ point: [x+dx,y+dy], bar: bar.id });
    }
  }
  return points;
}

/** 🖱️ Requires a guest hover transition after a keyboard edit without a canvas pointer move. */
export async function inspectStationaryHover3d(page, { startupTimeout = 90000 } = {}) {
  const host = page.locator(".semio-world-3d-host:visible").first();
  const canvas = host.locator("canvas:visible").first();
  const button = name => page.getByRole("button", { name, exact: true });
  const pallet = page.getByRole("treeitem", { name: "Euro pallet 1200 x 800", exact: true }).getByRole("button", { name: "Euro pallet 1200 x 800", exact: true });
  if (!await pallet.isVisible()) await button("Artifact").click();
  await pallet.click();
  await page.waitForFunction(() => {
    const node = document.querySelector(".semio-world-3d-host");
    const guest = JSON.parse(node?.getAttribute("data-guest-selection-json") || "{}");
    return guest.selectedIds?.includes("container:euro-pallet");
  }, null, { timeout: startupTimeout });
  const width = page.locator(`[data-ui-node-key="nest-nest3d-inspector.width.control"]`).first();
  let initialWidth;
  for (let attempt = 0; attempt < 3 && initialWidth === undefined; attempt++) {
    if (!await width.isVisible()) await button("Inspection").click();
    await width.waitFor({ state: "visible", timeout: startupTimeout });
    initialWidth = await width.inputValue({ timeout: 1000 }).catch(() => undefined);
  }
  assert.equal(Number(initialWidth), 1200, "The cold pallet width must be 1200 mm");
  await canvas.waitFor({ state: "visible", timeout: startupTimeout });
  if (await button("Close: Parts").isVisible()) await button("Close: Parts").click();
  await width.focus();
  const read = async key => JSON.parse(await host.getAttribute(key) || "null");
  const snapshot = async () => ({ box: await canvas.boundingBox(), camera: await read("data-viewport-camera-json"), instances: await read("data-instances-json"), revision: await host.getAttribute("data-world-geometry-revision"), painted: await read("data-selection-json"), guest: await read("data-guest-selection-json") });
  const before = await snapshot();
  assert.ok(before.box?.width > 0 && before.box?.height > 0, "A visible canvas is required");
  const THREE = createRequire(resolve("package.json"))("three");
  const candidates = stationaryPalletCandidates(before, THREE).slice(0, 100);
  assert.ok(candidates.length, "No projected far pallet bars; hover result is inconclusive");
  let hit;
  const probes = [];
  for (const candidate of candidates) {
    const unobstructed = await canvas.evaluate((element, p) => (() => { const hit = document.elementFromPoint(p[0], p[1]); return hit === element || Boolean(hit?.contains(element)); })(), candidate.point);
    if (!unobstructed) continue;
    await page.mouse.move(...candidate.point);
    const match = await page.waitForFunction(() => {
      const node = document.querySelector(".semio-world-3d-host");
      const painted = JSON.parse(node?.getAttribute("data-selection-json") || "{}");
      const guest = JSON.parse(node?.getAttribute("data-guest-selection-json") || "{}");
      return painted.hoverTarget?.id === "container:euro-pallet" && guest.hoveredId === "container:euro-pallet";
    }, null, { timeout: 350 }).catch(() => null);
    const painted = await read("data-selection-json"), guest = await read("data-guest-selection-json");
    if (painted?.hoverTarget?.id || guest?.hoveredId) probes.push({ ...candidate, host: painted?.hoverTarget?.id ?? null, guest: guest?.hoveredId ?? null });
    if (match) { hit = candidate; break; }
  }
  if (!hit) { const error = new Error("No projected far pallet bar yielded matching host and guest hover; result is inconclusive"); error.evidence = { candidates: candidates.length, probes, revision: before.revision, camera: before.camera, box: before.box }; throw error; }
  assert.equal(await width.evaluate(element => document.activeElement === element), true, "The width field lost keyboard focus during the physical hover probe");
  const hovered = await snapshot();
  assert.equal(hovered.revision, before.revision, "Geometry changed during candidate probing");
  await host.evaluate((original, box) => {
    const state = { moves: 0, events: [], originalConnected: true };
    const listener = event => { if (event.clientX >= box.x && event.clientX <= box.x + box.width && event.clientY >= box.y && event.clientY <= box.y + box.height) state.moves++; };
    const input = event => { if (event.target?.getAttribute?.("data-ui-node-key") === "nest-nest3d-inspector.width.control") state.events.push({ type: event.type, value: event.target.value, originalConnected: original.isConnected }); };
    const observer = new MutationObserver(() => { if (state.originalConnected && !original.isConnected) { state.originalConnected = false; state.events.push({ type: "host-removed" }); } });
    observer.observe(document, { childList: true, subtree: true });
    document.addEventListener("pointermove", listener, true);
    document.addEventListener("input", input, true);
    document.addEventListener("change", input, true);
    document.__stationaryHoverProbe = { state, listener, input, observer };
  }, hovered.box);
  try {
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText("1800");
    await page.keyboard.press("Tab");
    await page.waitForFunction(({ revision }) => {
      const node = document.querySelector(".semio-world-3d-host");
      const guest = JSON.parse(node?.getAttribute("data-guest-selection-json") || "{}");
      return node?.getAttribute("data-world-geometry-revision") !== revision && guest.hoveredId !== "container:euro-pallet";
    }, { revision: hovered.revision }, { timeout: startupTimeout }).catch(async error => { error.evidence = { hit, before: hovered, after: await snapshot(), pointer: await page.evaluate(() => document.__stationaryHoverProbe.state) }; throw error; });
    const after = await snapshot();
    const pointer = await page.evaluate(() => document.__stationaryHoverProbe.state);
    const moves = pointer.moves;
    assert.equal(moves, 0, "Chromium delivered a canvas pointer move during the keyboard edit");
    assert.equal(Number(await width.inputValue()), 1800, "The keyboard width edit was not accepted");
    assert.deepEqual(after.box, hovered.box, "The canvas moved during the stationary hover check");
    assert.deepEqual(after.camera, hovered.camera, "The camera moved during the stationary hover check");
    const oldBar = hovered.instances.find(row => row.id === hit.bar), newBar = after.instances.find(row => row.id === hit.bar);
    assert.ok(oldBar && newBar && JSON.stringify([oldBar.position,oldBar.rotation,oldBar.scale]) !== JSON.stringify([newBar.position,newBar.rotation,newBar.scale]), "The witnessed far bar did not move");
    assert.notEqual(after.guest?.hoveredId, "container:euro-pallet");
    await width.focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText("1200");
    await page.keyboard.press("Tab");
    await page.waitForFunction(({ revision }) => {
      const node = document.querySelector(".semio-world-3d-host");
      const guest = JSON.parse(node?.getAttribute("data-guest-selection-json") || "{}");
      return node?.getAttribute("data-world-geometry-revision") !== revision && guest.hoveredId === "container:euro-pallet";
    }, { revision: after.revision }, { timeout: startupTimeout }).catch(async error => { error.evidence = { hit, before: hovered, after, restored: await snapshot(), pointer: await page.evaluate(() => document.__stationaryHoverProbe.state) }; throw error; });
    const restored = await snapshot();
    const finalPointer = await page.evaluate(() => document.__stationaryHoverProbe.state);
    assert.equal(finalPointer.moves, 0, "Chromium delivered a canvas pointer move while restoring the width");
    assert.equal(Number(await width.inputValue()), 1200, "The keyboard width restoration was not accepted");
    assert.deepEqual(restored.box, hovered.box, "The canvas moved during restoration");
    assert.deepEqual(restored.camera, hovered.camera, "The camera moved during restoration");
    const restoredBar = restored.instances.find(row => row.id === hit.bar);
    assert.ok(restoredBar && JSON.stringify([oldBar.position,oldBar.rotation,oldBar.scale]) === JSON.stringify([restoredBar.position,restoredBar.rotation,restoredBar.scale]), "The witnessed bar did not return to its original geometry");
    return { outcome: "passed", point: hit.point, bar: hit.bar, pointerMoves: finalPointer.moves, pointer: finalPointer, before: { revision: hovered.revision, guest: hovered.guest, painted: hovered.painted, bar: oldBar }, after: { revision: after.revision, guest: after.guest, painted: after.painted, bar: newBar }, restored: { revision: restored.revision, guest: restored.guest, painted: restored.painted, bar: restoredBar } };
  } finally {
    await page.evaluate(() => { const probe = document.__stationaryHoverProbe; if (probe) { document.removeEventListener("pointermove", probe.listener, true); document.removeEventListener("input", probe.input, true); document.removeEventListener("change", probe.input, true); probe.observer.disconnect(); } delete document.__stationaryHoverProbe; });
  }
}
