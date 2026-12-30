/** 🧪️ Qualifies material assignments and construction-plane edits through the release UI. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { finishBoxWithPointer } from "./production/box-height-browser.mjs";
import { close, session, sleep } from "./production/checks-lib.mjs";
import { authoredValue, materialRecord, newConstructionPlane, objectIn, planeRecord } from "./cad-materials-plane-records.mjs";
import { actionsToggleSelector, artifactDockSelector, artifactObjectRowSelector, artifactRowSelector, controlPointerHits, drawingViewport, foldClearedArtifact, interactiveInRow, jsonExportSelector, objectMaterialSelector, planePickHit, selectChoiceSelector, treeRowPoint } from "./cad-materials-plane-ui.mjs";

const root = process.argv[2];
assert.ok(root, "Pass the exact static release directory");
const pin = [process.env.CAD_EXPECTED_RELEASE, process.env.CAD_EXPECTED_INDEX_SHA256, process.env.CAD_EXPECTED_PACKED_SHA256];
const [release, indexDigest, packedDigest] = pin.some(value => value !== undefined) ? pin : [
  "3c5f0a81d422",
  "d75f136c416f73bcd22b7272dbf242c07b6f709d13401c551f1770ae7be68228",
  "bbc8da33ca0697a6f0cb010bdde2d3377f9f28ca3a7eea82711ff3f12bc8fe97",
];
assert.match(release ?? "", /^[0-9a-f]{12}$/u, "Set the release ID alongside both expected hashes");
for (const digest of [indexDigest, packedDigest]) assert.match(digest ?? "", /^[0-9a-f]{64}$/u, "Set both expected SHA-256 hashes for the supplied release");
const manifestPath = process.env.CAD_NATIVE_STATIC_SITE === "1" ? "semio-site.json" : `r/${release}/🧾️packed.json`;
const expected = new Map([
  ["index.html", indexDigest],
  [manifestPath, packedDigest],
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
const reuseExample = process.argv.includes("--reuse-example");
const requireArtifactAria = process.argv.includes("--require-artifact-aria");
const requirePointerFold = process.argv.includes("--require-pointer-fold");
const evidence = { release, origin, fixture: reuseExample ? "default example" : "new document", phases: [], artifactSelections: [], exportFolds: [], faults: [] };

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
const treeRow = key => page.locator(artifactRowSelector(key));
const modifier = process.platform === "darwin" ? "Meta" : "Control";

async function clickUi(target, label) {
  try { await target.click(); }
  catch (error) { throw new Error(`${label}: ${error.message}`, { cause: error }); }
}

async function activateTreeRow(row, label) {
  await row.waitFor({ state: "visible" });
  assert.equal(await row.count(), 1, `Expected exactly one tree row for ${label}`);
  await row.scrollIntoViewIfNeeded();
  const point = await row.evaluate(treeRowPoint, interactiveInRow);
  if (point) await page.mouse.raw.click(point.x, point.y);
  else await row.press("Enter");
}

async function activateArtifactRow(row, label) {
  if (!await row.isVisible()) await clickUi(tab("Artifact"), `Open Artifact for ${label}`);
  await row.waitFor({ state: "visible" });
  assert.equal(await row.count(), 1, `Expected exactly one Artifact row for ${label}`);
  await row.scrollIntoViewIfNeeded();
  await row.focus();
  const focused = await row.evaluate(element => ({
    id: element.id,
    active: element.ownerDocument.activeElement?.id,
    disabled: element.getAttribute("aria-disabled"),
    tabIndex: element.tabIndex,
  }));
  assert.equal(focused.active, focused.id, `Artifact row cannot receive keyboard focus: ${JSON.stringify(focused)}`);
  assert.notEqual(focused.disabled, "true", `Artifact row is disabled: ${JSON.stringify(focused)}`);
  await row.press("Enter");
  return focused.id;
}

async function selectArtifactRow(row, label, nameField, expectedName) {
  const rowId = await activateArtifactRow(row, label);
  const readAria = () => row.getAttribute("aria-selected");
  const ariaSelected = await until(readAria, value => value === "true", `Waiting for Artifact state after Enter on ${label}`, 2200).catch(readAria);
  const selection = { id: label, row: rowId, ariaSelected, inspector: null };
  evidence.artifactSelections.push(selection);
  if (!await nameField.isVisible()) await clickUi(tab("Inspection"), `Open Inspection for ${label}`);
  await nameField.waitFor({ state: "visible" });
  selection.inspector = await until(() => nameField.inputValue(), value => value === expectedName, `Inspection did not show the name for ${label}`);
  console.log(JSON.stringify({ artifactSelection: selection }));
}

async function pickPlanePoint(fractions) {
  const viewport = world.locator(drawingViewport);
  await viewport.waitFor({ state: "visible" });
  const { point, hits } = await viewport.evaluate(planePickHit, fractions);
  assert.ok(point, `No candidate point hits the CAD drawing surface: ${JSON.stringify(hits)}`);
  await page.mouse.raw.move(point.x, point.y);
  await sleep(350);
  const hover = await viewport.evaluate(host => ({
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

async function pickObjectMaterial(boxId, value, label) {
  const panel = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.inspection"]');
  const panelTab = page.locator('[data-slot="panel-tab-button"][id="framework.panel.inspection"]');
  const trigger = page.locator(objectMaterialSelector);
  const readTrigger = () => trigger.evaluateAll(([node]) => {
    if (!node) return null;
    const active = node.ownerDocument.activeElement;
    return {
      tag: node.tagName,
      id: node.id,
      listId: node.getAttribute("aria-controls"),
      expanded: node.getAttribute("aria-expanded"),
      label: node.selectedOptions?.[0]?.label ?? node.textContent.trim(),
      focused: active === node,
      active: active && { tag: active.tagName, id: active.id, slot: active.getAttribute("data-slot") },
    };
  });
  const result = { attempts: [] };
  const measureClick = async () => {
    const attempt = { before: await readTrigger() };
    result.attempts.push(attempt);
    await trigger.scrollIntoViewIfNeeded();
    attempt.hits = await trigger.evaluate(controlPointerHits);
    const point = attempt.hits.hits.find(hit => hit.stack[0]?.ownsHit)?.point;
    assert.ok(point, "The visible Box material control did not own any sampled pointer hit");
    await trigger.evaluate(node => {
      const controller = new AbortController();
      const events = [];
      const id = node.id;
      window.__cadMaterialPointerTrace = { controller, events, node, id };
      for (const type of ["pointerdown", "focusin", "pointerup", "click"]) {
        node.ownerDocument.addEventListener(type, event => {
          const path = event.composedPath();
          const control = path.find(element => element instanceof Element && element.id === id);
          const target = event.target instanceof Element ? event.target : null;
          events.push({
            type,
            trusted: event.isTrusted,
            exact: Boolean(control),
            original: control === node,
            replaced: node.ownerDocument.getElementById(id) !== node,
            target: target && { tag: target.tagName, id: target.id, slot: target.closest("[data-slot]")?.getAttribute("data-slot") },
            point: event instanceof MouseEvent ? { x: event.clientX, y: event.clientY } : null,
          });
        }, { capture: true, signal: controller.signal });
      }
    });
    try {
      await page.mouse.raw.click(point.x, point.y);
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      attempt.after = await readTrigger();
    } finally {
      attempt.trace = await page.evaluate(() => {
        const { controller, events, node, id } = window.__cadMaterialPointerTrace;
        controller.abort();
        delete window.__cadMaterialPointerTrace;
        return { events, originalMounted: node.isConnected, sameNode: node.ownerDocument.getElementById(id) === node };
      });
    }
    const hit = event => event.trusted && event.exact && event.point?.x === point.x && event.point?.y === point.y;
    attempt.physical = ["pointerdown", "pointerup"].every(type => attempt.trace.events.some(event => event.type === type && hit(event)));
    attempt.click = attempt.trace.events.find(event => event.type === "click" && event.exact) ?? null;
    return attempt;
  };
  try {
    await until(shapeSelection, ids => isSelectedBox(ids, boxId), `The selected Box changed before Inspection opened: ${boxId}`);
    const readPanelState = async () => {
      const flags = await panelTab.evaluateAll(([node]) => node && ({
        pressed: node.getAttribute("aria-pressed"),
        selected: node.getAttribute("aria-selected"),
      }));
      return { flags, visible: await panel.isVisible() };
    };
    result.inspection = await until(readPanelState, row => row.visible || [row.flags?.pressed, row.flags?.selected].some(value => value === "true" || value === "false"),
      "The Inspection tab state was unavailable");
    const { visible, flags } = result.inspection;
    if (!visible && flags?.pressed !== "true" && flags?.selected !== "true") {
      const closed = panelTab.and(page.locator('[aria-pressed="false"], [aria-selected="false"]'));
      await clickUi(closed, "Open the inactive Inspection tab for the new Box");
      result.inspectionOpened = true;
    }
    await panel.waitFor({ state: "visible" });
    await trigger.waitFor({ state: "visible" });
    await until(() => trigger.evaluateAll(async ([node]) => {
      if (!node) return false;
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      return node.isConnected && node.getClientRects().length > 0;
    }), Boolean, "The selected Box's material trigger never stabilized");
    await until(shapeSelection, ids => isSelectedBox(ids, boxId), `Inspection did not retain the selected Box ${boxId}`);
    result.before = await readTrigger();
    if (result.before.tag === "SELECT") {
      await trigger.selectOption({ value });
    } else {
      if (result.before.expanded !== "true") {
        const first = await measureClick();
        const focusChanged = (!first.before?.focused && first.after?.focused)
          || first.trace.events.some(event => event.type === "focusin" && event.exact)
          || !first.trace.sameNode;
        if (first.after?.expanded !== "true" && focusChanged) {
          await trigger.focus();
          await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
          await trigger.click({ trial: true });
          if ((await readTrigger())?.expanded !== "true") await measureClick();
        }
        assert.ok(result.attempts.some(attempt => attempt.physical), "No trusted pointer press and release reached the Box material trigger");
        assert.ok(result.attempts.every(attempt => !attempt.trace.events.some(event => event.type === "click" && event.target?.id === "framework.panel.inspection")),
          "Clicking the material trigger replayed a separate Inspection tab activation");
      }
      result.open = await until(readTrigger, row => row?.expanded === "true" && row.listId, "The Box material trigger did not expand");
      const list = page.locator(`[role="listbox"][id=${JSON.stringify(result.open.listId)}]`);
      await list.waitFor({ state: "visible" });
      const option = page.locator(selectChoiceSelector(result.open.listId, value)).and(list.getByRole("option", { name: label, exact: true }));
      await clickUi(option, `Choose ${label} in the Box material list`);
    }
    result.selected = await until(readTrigger, row => row?.label === label, `The Box material control did not show ${label}`);
    console.log(JSON.stringify({ materialPicker: { stage: "selected", before: result.before, open: result.open, attempts: result.attempts, selected: result.selected } }));
  } catch (error) {
    result.after = await readTrigger().catch(() => null);
    result.selection = await shapeSelection().catch(() => null);
    result.visibleLists = await page.getByRole("listbox").evaluateAll(nodes => nodes.slice(0, 8)
      .map(node => ({ id: node.id, options: node.querySelectorAll('[role="option"]').length }))).catch(() => []);
    console.error(JSON.stringify({ materialPicker: { stage: "failed", ...result } }));
    throw error;
  }
}

async function openShapeActions() {
  const actions = world.locator(actionsToggleSelector);
  await actions.waitFor({ state: "visible" });
  if (await actions.getAttribute("aria-expanded") === "true") return;
  const result = { route: "pointer", expanded: false, artifactOpen: await page.locator(artifactDockSelector).isVisible() };
  evidence.exportFolds.push(result);
  try {
    await actions.click({ timeout: 1600 });
    await until(() => actions.getAttribute("aria-expanded"), value => value === "true", "Pointer did not open the Shape engagement pane", 900);
  } catch (error) {
    result.pointer = await actions.evaluate(controlPointerHits);
    result.interception = error.message.split("\n").filter(line => /intercept|receive pointer/u.test(line)).slice(0, 4);
    if (requirePointerFold) {
      console.error(JSON.stringify({ exportFoldFailure: result }));
      throw new Error("Trusted pointer did not open the Shape engagement fold", { cause: error });
    }
    result.route = "keyboard";
    await actions.focus();
    const focused = await actions.evaluate(button => button.ownerDocument.activeElement === button && !button.disabled);
    assert.ok(focused, "The Shape engagement fold must be focused and enabled before Enter");
    if (await actions.getAttribute("aria-expanded") !== "true") await page.keyboard.press("Enter");
  }
  await until(() => actions.getAttribute("aria-expanded"), value => value === "true", "Shape engagement pane did not open");
  result.expanded = true;
  console.log(JSON.stringify({ exportFold: result }));
}

async function exportDocument() {
  await openShapeActions();
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 50000 }),
    activateTreeRow(world.locator(jsonExportSelector), "Export JSON"),
  ]);
  const document = JSON.parse(await readFile(await download.path(), "utf8"));
  await test.settle();
  return document;
}

const shapeObjects = () => test.snap(undefined, { allowUnmounted: true });
const shapeSelection = () => test.selected({ allowUnmounted: true });
const shapeIds = async () => (await shapeObjects())?.map(object => object.id) ?? null;
const isSelectedBox = (ids, id) => ids?.length === 1 && ids[0] === id;
const colourMatches = (a, b) => JSON.stringify(a?.color) === JSON.stringify(b.color);

async function history(action) {
  await test.click(24, 246);
  await page.keyboard.press(action === "undo" ? `${modifier}+z` : `${modifier}+Shift+z`);
}

async function boxWithPointerHeight(x, y, initial) {
  await page.keyboard.press("Shift+B");
  await until(test.step, step => /first corner/iu.test(step), "Box did not start at the first corner");
  await test.click(x, y);
  await until(test.step, step => /opposite corner/iu.test(step), "Box did not accept the first corner");
  const corner = { x: x + 55, y: y + 22 };
  await test.click(corner.x, corner.y);
  await until(test.step, step => /height/iu.test(step), "Box did not accept its footprint");
  const committed = await finishBoxWithPointer(test, corner, initial.map(object => object.id), shapeIds);
  console.log(JSON.stringify({ boxHeight: committed.height, point: committed.point }));
}

async function drawNewBox(x, draw = test.box) {
  const initial = await until(shapeObjects, Array.isArray, "The Shape scene did not mount before drawing the Box", 15000);
  await draw(x, 320, initial);
  const known = new Set(initial.map(object => object.id));
  const built = await until(shapeObjects, items => {
    if (items?.length !== initial.length + 1) return false;
    const ids = new Set(items.map(object => object.id));
    return ids.size === items.length && initial.every(object => ids.has(object.id));
  }, "Box did not commit with all previous objects intact", 15000);
  const box = built.find(object => !known.has(object.id));
  assert.ok(box, "The committed Box must have a new object ID");
  await test.settle();
  const drawn = async () => (await shapeObjects())?.find(object => object.id === box.id) ?? null;
  return { box, drawn };
}

async function selectNewBox(x) {
  const { box, drawn } = await drawNewBox(x);
  for (const [offset, y] of [[30, 309], [25, 330], [45, 320], [35, 300]]) {
    await test.click(x + offset, y);
    if (isSelectedBox(await shapeSelection(), box.id)) break;
  }
  await until(shapeSelection, ids => isSelectedBox(ids, box.id), "The new box must be the selected object");
  return { box, drawn };
}

async function material() {
  const { box, drawn } = await drawNewBox(95, boxWithPointerHeight);
  const rowId = await activateArtifactRow(page.locator(artifactObjectRowSelector(box.id)), box.id);
  await until(shapeSelection, ids => isSelectedBox(ids, box.id), `Artifact did not select the new Box ${box.id}`);
  console.log(JSON.stringify({ boxSelection: { id: box.id, row: rowId, route: "Artifact Enter" } }));
  await pickObjectMaterial(box.id, "steel", "Steel");
  const steel = await until(drawn, object => object && !colourMatches(object, box), "Steel must change the drawn colour");
  assert.equal(steel.geometry, box.geometry);
  await history("undo");
  await until(drawn, object => object && colourMatches(object, box), "Undo must restore the prior colouring");
  await history("redo");
  await until(drawn, object => object && colourMatches(object, steel), "Redo must restore steel");
  await test.reload();
  const reloaded = await until(drawn, object => object?.id === box.id && colourMatches(object, steel), "The reloaded scene did not show Steel on the same Box");
  assert.deepEqual(reloaded, steel, "The material edit must survive reload with the same object and geometry");
  const document = await exportDocument();
  const object = objectIn(document, box.id);
  const stored = authoredValue(object, "material");
  assert.deepEqual(stored, { kind: "text", value: "steel" }, `Export did not retain the steel override for ${box.id}`);
  evidence.phases.push({ phase: "object material", id: box.id, geometry: box.geometry, colourBefore: box.color, colourAfter: steel.color, undo: true, redo: true, reload: true, stored: "steel" });
  console.log(JSON.stringify(evidence.phases.at(-1)));
}

async function layerMaterial() {
  const name = "Walls";
  const layerId = "layer-walls";
  const layerTree = treeRow(`cad-layer:${layerId}`);
  const layerName = page.locator('input[id$="cad-play-inspector.layer.name.input"]');
  await selectArtifactRow(layerTree, layerId, layerName, name);
  await pick(control("layer.material"), "Timber");
  const clearColour = page.getByRole("button", { name: "Use inherited colour", exact: true }).first();
  if (await clearColour.isVisible()) {
    await clearColour.click();
    await clearColour.waitFor({ state: "hidden" });
  }
  const source = await exportDocument();
  const layer = source.layers.find(record => record.id === layerId);
  assert.equal(layer?.name, name);
  assert.equal(layer?.material, "timber");
  assert.ok(!layer?.color, "The layer must leave its catalogue colour visible");
  const { box, drawn } = await selectNewBox(220);
  if (!await control("object.layer").isVisible()) await tab("Inspection").click();
  await pick(control("object.layer"), name);
  const inherited = await until(drawn, object => object?.color === "#b98a54", "Layer assignment did not inherit timber colour");
  await pick(control("object.material"), "Steel");
  const steel = await until(drawn, object => object?.color === "#8a929c", "Object material did not override layer colour with steel");
  await pick(control("object.material"), "(none)");
  await until(drawn, object => object && colourMatches(object, inherited), "Clear did not restore inherited colour");
  const committed = await exportDocument();
  materialRecord(committed, layer, inherited, undefined);
  assert.equal(inherited.geometry, box.geometry);
  assert.equal(steel.geometry, box.geometry);
  await test.reload();
  const reloaded = await until(drawn, object => object?.id === box.id && colourMatches(object, inherited), "Reload did not preserve the inherited material on the same object");
  assert.deepEqual(reloaded, inherited);
  materialRecord(await exportDocument(), layer, reloaded, undefined);
  evidence.phases.push({ phase: "layer material inheritance", layer: layer.id, id: box.id, inherited: inherited.color, steel: steel.color, cleared: true, reload: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));
}

async function planes() {
  const before = await exportDocument();
  await test.interaction("Plane from Three Points");
  await until(test.step, value => /origin/iu.test(value), "Plane from Three Points did not start");
  const prompts = [await test.step()];
  await pickPlanePoint([[0.44, 0.72], [0.48, 0.70], [0.42, 0.67]]);
  prompts.push(await until(test.step, value => /x axis/iu.test(value), "Expected the X-axis pick"));
  await pickPlanePoint([[0.69, 0.72], [0.64, 0.70], [0.62, 0.68]]);
  prompts.push(await until(test.step, value => /y side/iu.test(value), "Expected the Y-side pick"));
  await pickPlanePoint([[0.44, 0.47], [0.48, 0.49], [0.42, 0.51]]);
  await world.locator('[data-slot="window-tool-step-text"]').waitFor({ state: "hidden", timeout: 15000 });
  let document = await exportDocument();
  const created = newConstructionPlane(before, document);
  const { id, origin, xAxis, yAxis } = created;
  evidence.phases.push({ phase: "construction plane creation", id, origin, xAxis, yAxis, prompts, label: created.label, exported: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));
  const named = treeRow(`cad-plane:${id}`);
  const field = page.locator('input[id$="cad-play-inspector.plane.label.input"]');
  await selectArtifactRow(named, id, field, created.label);
  await clickUi(field, "Focus the exact plane name field");
  await field.press(`${modifier}+a`);
  await page.keyboard.type("CAD acceptance plane");
  await field.press("Enter");
  document = await exportDocument();
  const renamed = planeRecord(document, { ...created, label: "CAD acceptance plane" });
  await test.reload();
  if (!await named.isVisible()) await clickUi(tab("Artifact"), "Reopen Artifact after reload");
  await named.waitFor({ state: "visible" });
  await until(() => named.textContent(), text => text.includes("CAD acceptance plane"), "The exact plane row did not retain the renamed label");
  const reopened = await exportDocument();
  planeRecord(reopened, renamed);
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
  planeRecord(restored, renamed);
  evidence.phases.push({ phase: "construction plane activation and deletion", id, activated: true, deleted: true, restored: true });
  console.log(JSON.stringify(evidence.phases.at(-1)));
}

try {
  await test.open();
  if (!reuseExample) await test.newDocument();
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
  if (requireArtifactAria) {
    const unmarked = evidence.artifactSelections.filter(selection => selection.ariaSelected !== "true");
    assert.deepEqual(unmarked, [], "Artifact selection must also be exposed as aria-selected=true");
  }
  if (requirePointerFold) {
    assert.ok(foldClearedArtifact(evidence.exportFolds), "The Shape engagement fold must open by trusted pointer with Artifact visible");
  }
} finally {
  console.log(JSON.stringify({ ...evidence, browserLogs: test.logs.slice(-20) }));
  await test.close();
  await close();
  await stopServer();
}
