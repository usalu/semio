import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { PNG } from "pngjs";
import { dismissIntroduction, verifySavedChange } from "./pages-details.mjs";
import { placementFixture } from "./pages-placement-sample.mjs";
import { pointCloudPlacementFixture } from "./pages-point-cloud-sample.mjs";
import { installPlyTransferPause } from "./pages-ply-pause.mjs";

export const placementTarget = Object.freeze({ x: 0.3, rx: 30, scale: 1.5 });
const terms = {
  "en-US": { stock: "Glulam GL24h 100 × 400", section: "Representations", active: "Current representation", show: "Show representation", attach: "Attach file", scale: "Model scale", rotation: "Rotation X", reset: "Reset placement", skip: "Skip" },
  "de-DE": { stock: "BSH GL24h 100 × 400", section: "Darstellungen", active: "Aktuelle Darstellung", show: "Darstellung anzeigen", attach: "Datei hinzufügen", scale: "Modellmaßstab", rotation: "Drehung X", reset: "Platzierung zurücksetzen", skip: "Überspringen" },
};

async function reveal(page, name) {
  const panel = page.getByRole("tabpanel", { name, exact: true });
  if (!await panel.isVisible()) await page.getByRole("tab", { name, exact: true }).click({ timeout: 10_000 });
  return panel;
}

/** 🎨️ Measures the fixture's colored silhouette and ignores the rest of the canvas. */
export function placementRaster(bytes, pointCloud = false) {
  const { data, width, height } = PNG.sync.read(bytes);
  const mask = Buffer.alloc(width * height);
  let count = 0;
  for (let index = 0; index < mask.length; index += 1) {
    const offset = index * 4;
    const red = data[offset], green = data[offset + 1], blue = data[offset + 2], alpha = data[offset + 3];
    const component = pointCloud ? green : red;
    const opposite = pointCloud ? red : green;
    if (alpha >= 180 && component >= 70 && blue >= 70 && Math.min(component, blue) > opposite * 1.5 + 15) {
      mask[index] = 1;
      count += 1;
    }
  }
  return { count, digest: createHash("sha256").update(String(width) + "x" + height + ":").update(mask).digest("hex") };
}

/** 🧭️ Checks the projected representation in the exact mounted preview. */
export function placementProjected({ surface, uri, placement, pointCloud }) {
  const host = [...document.querySelectorAll(".semio-world-3d-host")].find(element => element.dataset.surfaceId === surface);
  let placed;
  if (pointCloud) {
    const points = JSON.parse(host?.getAttribute("data-points-json") ?? "[]");
    placed = points.find(entry => entry.url === uri && entry.format === "ply");
  } else {
    const meshes = JSON.parse(host?.getAttribute("data-meshes-json") ?? "[]");
    const instances = JSON.parse(host?.getAttribute("data-instances-json") ?? "[]");
    const mesh = meshes.find(entry => entry.url === uri);
    placed = mesh && instances.find(instance => instance.meshId === mesh.id);
  }
  if (!placed) return false;
  const halfAngle = placement.rx * Math.PI / 360;
  const close = (values, expected) => Array.isArray(values) && values.length === expected.length &&
    values.every((value, index) => Math.abs(value - expected[index]) < 0.0001);
  return close(placed.position, [placement.x, 0, 0]) &&
    close(placed.rotation, [Math.sin(halfAngle), 0, 0, Math.cos(halfAngle)]) &&
    (pointCloud ? typeof placed.scale === "number" && Math.abs(placed.scale - placement.scale) < 0.0001 : close(placed.scale, Array(3).fill(placement.scale)));
}

async function paintedModel(world, signal, distinctFrom, pointCloud = false) {
  const canvas = world.locator("canvas").first();
  const expires = performance.now() + 15_000;
  do {
    signal?.throwIfAborted();
    const raster = placementRaster(await canvas.screenshot({ timeout: 5000 }), pointCloud);
    if (raster.count >= 20 && raster.digest !== distinctFrom) return raster;
  } while (performance.now() < expires);
  assert.fail(`The attached ${pointCloud ? "PLY" : "GLB"} did not produce the expected painted silhouette`);
}

/** 📍️ Places an independently decoded representation, checks its projected transform, reloads it and resets its pose. */
export async function exercisePlacement(page, labels, signal, { pointCloud = false } = {}) {
  const strings = terms[labels.locale];
  assert.ok(strings, "Unknown Sourcing locale");
  const fixture = pointCloud ? pointCloudPlacementFixture() : placementFixture();
  const activeName = strings.active + " · " + fixture.name;
  const showName = strings.show + " · " + fixture.name;
  const uri = "blob:" + fixture.sha256;

  const selectStock = async () => {
    signal?.throwIfAborted();
    const pool = await reveal(page, labels.pool);
    const stock = pool.getByText(strings.stock, { exact: true }).first();
    await stock.waitFor({ timeout: 60_000 });
    await dismissIntroduction(page, strings);
    await stock.click({ timeout: 15_000 });
    return reveal(page, "Details");
  };

  const selectRepresentations = async details => {
    if (await details.getByRole("button", { name: activeName, exact: true }).isVisible()) return;
    if (await details.getByRole("button", { name: showName, exact: true }).isVisible()) return;
    const section = details.locator('[data-ui-node-key="sourcing-details-section"]').getByRole("combobox").or(
      details.locator('[data-ui-node-key="sourcing-details-section"][role="combobox"]'));
    await section.click({ timeout: 10_000 });
    await page.getByRole("option", { name: strings.section, exact: true }).filter({ visible: true }).click({ timeout: 10_000 });
  };

  const details = await selectStock();
  await selectRepresentations(details);
  if (pointCloud) await page.evaluate(installPlyTransferPause, Array.from(fixture.bytes));
  await verifySavedChange(page, async () => {
    const upload = details.getByRole("button", { name: strings.attach, exact: true });
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), upload.click()]);
    await chooser.setFiles({ name: fixture.name, mimeType: fixture.mediaType, buffer: fixture.bytes });
  }, () => details.getByRole("button", { name: activeName, exact: true }).waitFor({ timeout: 15_000 }));
  assert.equal(await details.getByRole("button", { name: activeName, exact: true }).isDisabled(), true);

  const projection = async placement => {
    const preview = await reveal(page, labels.preview);
    const projectionFields = pointCloud ? "[data-points-json]" : "[data-instances-json][data-meshes-json]";
    const world = preview.locator(".semio-world-3d-host" + projectionFields).filter({ visible: true }).first();
    await world.waitFor({ timeout: 15_000 });
    const surface = await world.getAttribute("data-surface-id");
    await page.waitForFunction(placementProjected, { surface, uri, placement, pointCloud }, { timeout: 15_000 });
    return world;
  };

  const origin = { x: 0, rx: 0, scale: 1 };
  if (pointCloud) {
    const world = await projection(origin);
    await page.waitForFunction(() => globalThis.__pagesPlyPause?.().held, null, { timeout: 15_000 });
    const { url } = await page.evaluate(() => globalThis.__pagesPlyPause());
    const deadline = performance.now() + 15_000;
    let matching = page.workers().filter(worker => worker.url() === url);
    while (!matching.length && performance.now() < deadline) {
      signal?.throwIfAborted();
      await new Promise(resolve => setTimeout(resolve, 50));
      matching = page.workers().filter(worker => worker.url() === url);
    }
    assert.equal(matching.length, 1, "The held transfer belongs to exactly one live worker");
    const closed = new Promise(resolve => matching[0].once("close", resolve));
    const cancel = labels.locale === "de-DE" ? "Laden der Netze abbrechen" : "Cancel mesh loading";
    const resume = labels.locale === "de-DE" ? "Laden der Netze fortsetzen" : "Resume mesh loading";
    await world.getByRole("button", { name: cancel, exact: true }).click({ timeout: 15_000 });
    await page.waitForFunction(() => globalThis.__pagesPlyPause?.().retired, null, { timeout: 15_000 });
    let timer;
    try { await Promise.race([closed, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error("Held PLY worker did not close")), 15_000); })]); }
    finally { clearTimeout(timer); }
    await world.getByRole("button", { name: resume, exact: true }).click({ timeout: 15_000 });
  }
  const initial = await paintedModel(await projection(origin), signal, undefined, pointCloud);
  const current = { ...origin };
  for (const [part, label] of [["x", "Position X"], ["rx", strings.rotation], ["scale", strings.scale]]) {
    const panel = await reveal(page, "Details");
    const number = panel.getByRole("spinbutton", { name: label, exact: true });
    current[part] = placementTarget[part];
    await verifySavedChange(page, async () => {
      await number.fill(String(current[part]));
      await number.press("Enter");
    }, () => projection(current));
  }
  const moved = await paintedModel(await projection(current), signal, initial.digest, pointCloud);

  await page.reload({ waitUntil: "domcontentloaded" });
  const restored = await selectStock();
  await selectRepresentations(restored);
  await restored.getByRole("button", { name: activeName, exact: true }).waitFor({ timeout: 15_000 });
  await paintedModel(await projection(current), signal, undefined, pointCloud);
  await reveal(page, "Details");
  await verifySavedChange(page, () => restored.getByRole("button", { name: strings.reset, exact: true }).click(), () => projection(origin));
  await page.reload({ waitUntil: "domcontentloaded" });
  const resetDetails = await selectStock();
  await selectRepresentations(resetDetails);
  await resetDetails.getByRole("button", { name: activeName, exact: true }).waitFor({ timeout: 15_000 });
  await resetDetails.getByRole("button", { name: strings.reset, exact: true }).waitFor({ state: "detached", timeout: 10_000 });
  const reset = await paintedModel(await projection(origin), signal, undefined, pointCloud);
  return { name: fixture.name, sha256: fixture.sha256, mediaType: fixture.mediaType, byteLength: fixture.bytes.length, verified: true, persisted: true, reset: true, ...(pointCloud ? { cancelledWorkerClosed: true, resumedAndPainted: true } : {}), painted: [initial.count, moved.count, reset.count] };
}
