import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";

export class Hover3dInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "Hover3dInconclusive"; this.evidence = evidence; }
}

/** 🎯️ Physically probes scene identities and checks guest selection on one live run. */
export async function inspectHover3d(page, { startNest, startupTimeout = 90000 } = {}) {
  const evidence = { samples: [], probes: [], carton: { outcome: "pending" }, cage: { outcome: "pending" } };
  const stop = message => { throw new Hover3dInconclusive(message, evidence); };
  const button = name => page.getByRole("button", { name, exact: true });
  const control = key => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`).first();
  if (!await control("workLimit").isVisible()) await button("Inspection").click();
  await control("workLimit").waitFor({ state: "visible", timeout: startupTimeout });
  await control("objective").click();
  await page.getByRole("option", { name: "Subset sum (volume)", exact: true }).click();
  await control("targetVolume").fill("500000000"); await control("targetVolume").press("Tab");
  await control("workLimit").fill("1000000"); await control("workLimit").press("Tab");
  const prefix = await startNest(page, /^Running\b/);
  evidence.run = prefix;
  const status = page.locator(`[data-ui-node-key="${prefix}.status"]`);
  const running = async phase => {
    if (!await status.isVisible()) await button("Tool runs").click();
    const text = (await status.innerText()).trim();
    evidence.samples.push({ phase, text });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) stop(`Run finished ${phase}`);
    assert.match(text, /^Running\b/);
  };
  await running("before hover");
  const host = page.locator(".semio-world-3d-host:visible").first();
  const canvas = host.locator("canvas:visible").first();
  await canvas.waitFor({ state: "visible", timeout: startupTimeout });
  if (await button("Close: Parts").isVisible()) await button("Close: Parts").click();
  const read = async key => JSON.parse(await host.getAttribute(key) || "null");
  const unobstructed = point => host.evaluate((element, p) => {
    const hit = document.elementFromPoint(p[0], p[1]);
    return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-surface-control],[data-canvas-outline]");
  }, point);
  const snapshot = async () => ({ box: await canvas.boundingBox(), camera: await read("data-viewport-camera-json"), instances: await read("data-instances-json"), meshes: await read("data-meshes-json"), revision: await host.getAttribute("data-world-geometry-revision") });
  const find = async (candidates, wanted, bucket) => {
    for (const point of candidates) {
      if (!await unobstructed(point)) continue;
      await page.mouse.move(...point);
      await page.waitForFunction(({ wanted }) => {
        const node = document.querySelector(".semio-world-3d-host");
        const state = JSON.parse(node?.getAttribute("data-selection-json") || "{}");
        return wanted.includes(state.hoverTarget?.id);
      }, { wanted }, { timeout: 125 }).catch(() => null);
      const painted = await read("data-selection-json");
      const guest = await read("data-guest-selection-json");
      const id = painted?.hoverTarget?.id;
      if (id && !evidence.probes.some(p => p.id === id)) evidence.probes.push({ id, point, guestHover: guest?.hoveredId ?? null });
      if (wanted.includes(id)) {
        bucket.hover = { id, point, painted: painted.hoverTarget, guest: guest?.hoveredId ?? null };
        return { id, point };
      }
    }
  };
  const select = async (hit, bucket) => {
    const before = await read("data-guest-selection-json");
    if (before?.selectedIds?.includes(hit.id)) stop(`Identity already guest-selected before physical click: ${hit.id}`);
    await page.mouse.click(...hit.point);
    const selected = await page.waitForFunction(({ id }) => {
      const node = document.querySelector(".semio-world-3d-host");
      const guest = JSON.parse(node?.getAttribute("data-guest-selection-json") || "{}");
      return guest.selectedIds?.includes(id);
    }, { id: hit.id }, { timeout: 5000 }).catch(() => null);
    bucket.after = { painted: await read("data-selection-json"), guest: await read("data-guest-selection-json") };
    if (!selected) stop(`Host hover matched ${hit.id}, but physical click did not publish guest selection`);
    assert.ok(bucket.after.painted?.selectedIds?.includes(hit.id), "Host and guest must publish the same selected identity");
    bucket.outcome = "passed";
  };
  const initial = await snapshot();
  if (!initial.box || !Array.isArray(initial.instances)) stop("Visible world scene not available");
  evidence.initial = { box: initial.box, camera: initial.camera, revision: initial.revision };
  const large = initial.instances.filter(row => /^copy:carton-large#[0-3]$/.test(row.id) && row.interactionId === row.id).map(row => row.id);
  if (!large.length) stop("No authored placed large carton is in the rendered scene");
  const { x, y, width, height } = initial.box;
  const scan = [[.50,.65],[.48,.68],[.52,.68],[.50,.72], ...Array.from({ length: 99 }, (_, i) => [.15 + (i % 11) * .07, .18 + Math.floor(i / 11) * .08])]
    .map(([u,v]) => [x + width * u, y + height * v]);
  const hit = await find(scan, large, evidence.carton);
  if (!hit) stop("Bounded physical scan found no visible authored large carton");
  await select(hit, evidence.carton);
  await running("after carton selection");

  const fresh = await snapshot();
  evidence.cage.scene = { box: fresh.box, camera: fresh.camera, revision: fresh.revision };
  const bars = (fresh.instances || []).filter(row => row.interactionId === "container:euro-pallet" && row.meshId === "nest:unit").slice(0, 12);
  evidence.cage.bars = bars.length;
  const candidates = [];
  if (fresh.box && fresh.camera?.projection === "perspective" && Number.isFinite(fresh.camera.fov) && bars.length) {
    const THREE = createRequire(resolve("package.json"))("three");
    const camera = new THREE.PerspectiveCamera(fresh.camera.fov, fresh.box.width / fresh.box.height, .001, 100000);
    camera.position.fromArray(fresh.camera.position); camera.up.fromArray(fresh.camera.up || [0,0,1]);
    camera.zoom = fresh.camera.zoom || 1; camera.lookAt(new THREE.Vector3().fromArray(fresh.camera.target)); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
    for (const bar of bars) for (const t of [.25,.5,.75]) {
      const q = new THREE.Quaternion().fromArray(bar.rotation || [0,0,0,1]);
      const v = new THREE.Vector3(t * bar.scale[0], .5 * bar.scale[1], .5 * bar.scale[2]).applyQuaternion(q).add(new THREE.Vector3().fromArray(bar.position)).project(camera);
      if (Math.abs(v.z) > 1 || Math.abs(v.x) > 1 || Math.abs(v.y) > 1) continue;
      const point = [fresh.box.x + (v.x + 1) * fresh.box.width / 2, fresh.box.y + (1 - v.y) * fresh.box.height / 2];
      for (const [dx,dy] of [[0,0],[-1,0],[1,0],[0,-1],[0,1]]) candidates.push([point[0]+dx,point[1]+dy]);
    }
  }
  evidence.cage.candidateCount = candidates.length;
  evidence.cage.candidateLimit = 60;
  const cage = await find(candidates.slice(0, 60), ["container:euro-pallet"], evidence.cage);
  if (cage) { await select(cage, evidence.cage); await running("after cage selection"); }
  else { evidence.cage.outcome = "inconclusive"; evidence.cage.reason = candidates.length ? "No projected unobstructed cage point produced the host hover identity" : "No usable perspective camera or projected cage points"; }
  evidence.outcome = "carton passed; cage " + evidence.cage.outcome;
  return evidence;
}
