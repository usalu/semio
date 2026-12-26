/** 🧪️ Qualifies material assignments and construction-plane edits through the release UI. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { close, session, sleep } from "./production/checks-lib.mjs";

const root = process.argv[2];
assert.ok(root, "Pass the exact static release directory");
const release = "3c5f0a81d422";
const expected = new Map([
  ["index.html", "d75f136c416f73bcd22b7272dbf242c07b6f709d13401c551f1770ae7be68228"],
  [`r/${release}/🧾️packed.json`, "bbc8da33ca0697a6f0cb010bdde2d3377f9f28ca3a7eea82711ff3f12bc8fe97"],
]);
for (const [file, hash] of expected) assert.equal(createHash("sha256").update(await readFile(join(root, file))).digest("hex"), hash, `Release changed at ${file}`);
const { server, origin } = await serveStaticSite(root);
const stopServer = () => {
  server.closeAllConnections();
  return new Promise(resolve => server.close(resolve));
};
const test = await session(`${origin}/?plugin=cad&role=editor&example=default`).catch(async error => {
  await close();
  await stopServer();
  throw error;
});
const { page } = test;
page.setDefaultTimeout(9000);
const world = page.locator("#cad-play-shape");
const evidence = { release, origin, phases: [], faults: [] };

async function until(read, accepts, label, timeout = 10000) {
  const end = Date.now() + timeout;
  let observed;
  do {
    observed = await read();
    if (accepts(observed)) return observed;
    await sleep(180);
  } while (Date.now() < end);
  assert.fail(`${label}; observed ${JSON.stringify(observed).slice(0, 340)}`);
}

const tab = name => page.locator("[data-slot=panel-tab-button]").filter({ hasText: name }).first();
const control = id => page.locator(`[id$="cad-play-inspector.${id}.select"]`).first();
const treeRow = key => page.locator(`[role="treeitem"][id$="/${key}"]:visible`).first();
const modifier = process.platform === "darwin" ? "Meta" : "Control";

async function clickUi(target, label) {
  try { await target.click(); }
  catch (error) { throw new Error(`${label}: ${error.message}`, { cause: error }); }
}

async function pickPlanePoint(fractions) {
  const point = await world.locator(".semio-world-3d-host").evaluate((host, candidates) => {
    const bounds = host.getBoundingClientRect();
    for (const [fx, fy] of candidates) {
      const x = Math.round(bounds.x + bounds.width * fx), y = Math.round(bounds.y + bounds.height * fy);
      const hit = document.elementFromPoint(x, y);
      if (hit?.closest(".semio-world-3d-host") === host) return { x, y, target: hit.tagName };
    }
    return null;
  }, fractions);
  assert.ok(point, "No candidate point hits the CAD drawing surface");
  await page.mouse.raw.move(point.x, point.y);
  await sleep(350);
  const hover = await world.locator(".semio-world-3d-host").evaluate(host => ({
    target: host.dataset.hoverPaintId ?? null,
    utility: JSON.parse(host.dataset.selectionJson ?? "{}").activeUtility ?? null,
    boundary: document.activeElement?.tagName,
  }));
  console.log(`Plane pick ${JSON.stringify({ ...point, hover })}`);
  await page.mouse.raw.click(point.x, point.y);
}

async function pick(locator, label) {
  if (await locator.evaluate(node => node.tagName === "SELECT")) await locator.selectOption({ label });
  else {
    await locator.click();
    await page.getByRole("option", { name: label, exact: true }).click();
  }
  await until(() => locator.evaluate(node => node.selectedOptions?.[0]?.label ?? node.textContent.trim()), text => text === label, `selected ${label}`);
}

async function exportDocument() {
  const input = world.getByPlaceholder("Search entries");
  const actions = world.locator('[data-slot="window-engagement-overlay"]').getByRole("button", { name: "Actions", exact: true });
  if (!await input.isVisible()) await clickUi(actions, "Open the focused Shape Actions overlay");
  await input.fill("port");
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 50000 }),
    clickUi(page.getByRole("button", { name: /^Export JSON/u }), "Activate the Export JSON action"),
  ]);
  const document = JSON.parse(await readFile(await download.path(), "utf8"));
  await test.settle();
  return document;
}

const objectIn = (document, id) => document.models.flatMap(model => model.semioModel?.elements ?? []).find(object => object.id === id);
const planeIn = (document, id) => document.constructionPlanes.find(plane => plane.id === id);
const authoredValue = (object, key) => object?.psets?.find(set => set.name === "cad")?.properties?.find(property => property.key === key)?.value;
const colourMatches = (a, b) => JSON.stringify(a?.color) === JSON.stringify(b.color);

async function history(action) {
  await test.click(24, 246);
  await page.keyboard.press(action === "undo" ? `${modifier}+z` : `${modifier}+Shift+z`);
}

async function selectNewBox(x) {
  const initial = await test.snap();
  await test.box(x, 320);
  const built = await test.until(items => items.length === initial.length + 1, 15000);
  assert.ok(built, "Box did not commit");
  const box = built.find(object => !initial.some(previous => previous.id === object.id));
  await test.settle();
  for (const [offset, y] of [[30, 309], [25, 330], [45, 320], [35, 300]]) {
    await test.click(x + offset, y);
    if ((await test.selected()).includes(box.id)) break;
  }
  assert.deepEqual(await test.selected(), [box.id], "The new box must be the selected object");
  const drawn = async () => (await test.snap()).find(object => object.id === box.id);
  return { box, drawn };
}

async function material() {
  const { box, drawn } = await selectNewBox(95);
  if (!await control("object.material").isVisible()) await tab("Inspection").click();
  await pick(control("object.material"), "Steel");
  const steel = await until(drawn, object => object && !colourMatches(object, box), "Steel must change the drawn colour");
  assert.equal(steel.geometry, box.geometry);
  await history("undo");
  await until(drawn, object => object && colourMatches(object, box), "Undo must restore the prior colouring");
  await history("redo");
  await until(drawn, object => object && colourMatches(object, steel), "Redo must restore steel");
  await test.reload();
  assert.deepEqual(await drawn(), steel, "The material edit must survive reload with the same object and geometry");
  const document = await exportDocument();
  const object = objectIn(document, box.id);
  const stored = authoredValue(object, "material");
  assert.deepEqual(stored, { kind: "text", value: "steel" }, `Export did not retain the steel override for ${box.id}`);
  evidence.phases.push({ phase: "object material", id: box.id, geometry: box.geometry, colourBefore: box.color, colourAfter: steel.color, undo: true, redo: true, reload: true, stored: "steel" });
  console.log(JSON.stringify(evidence.phases.at(-1)));
}

async function layerMaterial() {
  const name = "Walls";
  const layerTree = treeRow("cad-layer:layer-walls");
  if (!await layerTree.isVisible()) await clickUi(tab("Artifact"), "Open Artifact to select the Walls layer");
  await clickUi(layerTree.getByText(name, { exact: true }), "Select the authored Walls row");
  if (!await control("layer.material").isVisible()) await clickUi(tab("Inspection"), "Open Inspection for the Walls layer");
  await pick(control("layer.material"), "Timber");
  const clearColour = page.getByRole("button", { name: "Use inherited colour", exact: true }).first();
  if (await clearColour.isVisible()) {
    await clearColour.click();
    await clearColour.waitFor({ state: "hidden" });
  }
  const source = await exportDocument();
  const layer = source.layers.find(record => record.name === name);
  assert.equal(layer?.material, "timber");
  assert.ok(!layer?.color, "The layer must leave its catalogue colour visible");
  const { box, drawn } = await selectNewBox(220);
  if (!await control("object.layer").isVisible()) await tab("Inspection").click();
  await pick(control("object.layer"), name);
  const inherited = await until(drawn, object => object?.color === "#b98a54", "Layer assignment did not inherit timber colour");
  await pick(control("object.material"), "Steel");
  const steel = await until(drawn, object => object && !colourMatches(object, inherited), "Object material did not override layer colour");
  await pick(control("object.material"), "(none)");
  await until(drawn, object => object && colourMatches(object, inherited), "Clear did not restore inherited colour");
  const committed = await exportDocument();
  const object = objectIn(committed, box.id);
  assert.deepEqual(authoredValue(object, "layer"), { kind: "text", value: layer.id });
  assert.equal(authoredValue(object, "material"), undefined);
  assert.equal(committed.layers.find(row => row.id === layer.id)?.material, "timber");
  assert.equal(inherited.geometry, steel.geometry);
  evidence.phases.push({ phase: "layer material inheritance", layer: layer.id, id: box.id, inherited: inherited.color, steel: steel.color, cleared: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));
}

async function planes() {
  await test.search("pl");
  await until(test.step, value => /origin/iu.test(value), "Plane from Three Points did not start");
  const prompts = [await test.step()];
  await pickPlanePoint([[0.44, 0.72], [0.48, 0.70], [0.42, 0.67]]);
  prompts.push(await until(test.step, value => /x axis/iu.test(value), "Expected the X-axis pick"));
  await pickPlanePoint([[0.69, 0.72], [0.64, 0.70], [0.62, 0.68]]);
  prompts.push(await until(test.step, value => /y side/iu.test(value), "Expected the Y-side pick"));
  await pickPlanePoint([[0.44, 0.47], [0.48, 0.49], [0.42, 0.51]]);
  await world.locator('[data-slot="window-tool-step-text"]').waitFor({ state: "hidden", timeout: 15000 });
  let document = await exportDocument();
  const created = document.constructionPlanes.find(plane => plane.label === "P1");
  assert.ok(created?.id && created.origin && created.xAxis && created.yAxis, "Export must contain the complete created plane");
  const { id, origin, xAxis, yAxis } = created;
  assert.ok([origin, xAxis, yAxis].every(axis => axis.length === 3 && axis.every(Number.isFinite)));
  const dot = xAxis.reduce((sum, component, axis) => sum + component * yAxis[axis], 0);
  assert.ok(Math.abs(dot) < 1e-6 && [xAxis, yAxis].every(axis => Math.abs(Math.hypot(...axis) - 1) < 1e-6), "Plane axes must be orthonormal");
  evidence.phases.push({ phase: "construction plane creation", id, origin, xAxis, yAxis, prompts, label: "P1", exported: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));
  const named = treeRow(`cad-plane:${id}`);
  if (!await named.isVisible()) await clickUi(tab("Artifact"), "Open Artifact to select the new plane");
  await clickUi(named.getByText("P1", { exact: true }), "Select the exact P1 plane row");
  const field = page.locator('input[id$="cad-play-inspector.plane.label.input"]').first();
  if (!await field.isVisible()) await clickUi(tab("Inspection"), "Open Inspection for the exact P1 plane");
  assert.equal(await field.inputValue(), "P1");
  await field.fill("CAD acceptance plane");
  await field.press("Enter");
  await until(() => field.inputValue(), value => value === "CAD acceptance plane", "Plane rename needs to settle");
  document = await exportDocument();
  assert.deepEqual(planeIn(document, id), { ...created, label: "CAD acceptance plane" }, "Rename changed the frame or identity");
  await test.reload();
  if (!await named.isVisible()) await clickUi(tab("Artifact"), "Reopen Artifact after reload");
  await named.getByText("CAD acceptance plane", { exact: true }).waitFor({ timeout: 10000 });
  const reopened = await exportDocument();
  assert.deepEqual(planeIn(reopened, id), planeIn(document, id), "Reload changed the renamed plane record");
  evidence.phases.push({ phase: "construction plane rename", id, label: "CAD acceptance plane", reload: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));

  if (!await named.isVisible()) await clickUi(tab("Artifact"), "Open Artifact for the renamed plane actions");
  await named.hover();
  await clickUi(named.getByRole("button", { name: "Draw on this plane" }), "Activate the exact renamed plane from its row");
  const marker = world.locator('[data-slot="world-annotation-list"] li').filter({ hasText: "CAD acceptance plane" });
  await marker.waitFor({ state: "attached" });
  await named.hover();
  await clickUi(named.getByRole("button", { name: "Delete", exact: true }), "Delete the exact renamed plane from its row");
  await named.waitFor({ state: "detached" });
  await history("undo");
  await named.waitFor();
  const restored = await exportDocument();
  assert.deepEqual(planeIn(restored, id), planeIn(reopened, id), "Undo must restore the exact deleted plane");
  evidence.phases.push({ phase: "construction plane activation and deletion", id, activated: true, deleted: true, restored: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));
}

try {
  await test.open();
  await test.newDocument();
  for (const [name, run] of [["material", material], ["plane", planes], ["layer", layerMaterial]]) {
    if (process.env.ONLY && !process.env.ONLY.split(",").includes(name)) continue;
    console.log(`Verifying ${name} at ${origin}`);
    try { await run(); }
    catch (error) {
      const controls = await page.locator('[id*="plane"], [id$="material.select"]').evaluateAll(nodes => nodes.slice(0, 20).map(node => [node.id, node.textContent.slice(0, 80)])).catch(() => []);
      evidence.faults.push({ name, message: error.message.split("\n").slice(0, 9).join("\n"), step: await test.step().catch(() => null), stopped: await test.stopped().catch(() => null), controls });
      console.error(JSON.stringify(evidence.faults.at(-1)));
      await test.settle();
      process.exitCode = 1;
    }
  }
  assert.equal(await test.stopped(), null);
  assert.deepEqual(test.logs.filter(entry => entry.startsWith("pageerror ")), []);
} finally {
  console.log(JSON.stringify({ ...evidence, browserLogs: test.logs.slice(-20) }));
  await test.close();
  await close();
  await stopServer();
}
