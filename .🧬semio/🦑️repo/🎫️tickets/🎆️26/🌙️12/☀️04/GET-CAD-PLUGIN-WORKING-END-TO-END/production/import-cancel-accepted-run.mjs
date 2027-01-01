/** 🛑️ Strict accepted-file import cancellation through the visible CAD progress control, followed by a small successful import. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, rmdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { close, session, shape, sleep } from "./checks-lib.mjs";
import { assertActiveCancelOrder, installActiveCancelReadProbe } from "./cad-cancel-active-order.mjs";

const url = process.argv[2];
if (!url) throw new Error("usage: import-cancel-accepted-run.mjs <url> | --fixture-only");
const scenario = process.env.CAD_IMPORT_VERIFY_ONLY === "1" ? "verify" : process.env.CAD_CANCEL_FIXTURE ?? "obj";
if (scenario !== "obj" && scenario !== "scene" && scenario !== "verify") throw new Error(`unknown CAD_CANCEL_FIXTURE: ${scenario}`);

const cube = Buffer.from(`o cancel-fixture
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
v 0 0 1
v 1 0 1
v 1 1 1
v 0 1 1
f 1 4 3 2
f 5 6 7 8
f 1 2 6 5
f 2 3 7 6
f 3 4 8 7
f 4 1 5 8
`);
const cells = 1;
const objectCount = 99;
const vertices = [];
const faces = [];
const rows = [];
for (let object = 0; object < objectCount; object++) {
  rows.push(`o cancel-fixture-${object}`);
  const indices = new Map();
  const vertex = point => {
    const key = point.join(" ");
    if (!indices.has(key)) {
      vertices.push(point);
      indices.set(key, vertices.length);
    }
    return indices.get(key);
  };
  for (let fixed = 0; fixed < 3; fixed++) {
    const axes = [0, 1, 2].filter(axis => axis !== fixed);
    const [first, second] = axes;
    const sign = (first === 0 && second === 1) || (first === 1 && second === 2) ? 1 : -1;
    for (const side of [0, cells]) {
      const outward = side === cells ? 1 : -1;
      const flip = sign !== outward;
      for (let u = 0; u < cells; u++) {
        for (let v = 0; v < cells; v++) {
          const point = (du, dv) => {
            const result = [0, 0, 0];
            result[fixed] = side;
            result[first] = u + du;
            result[second] = v + dv;
            result[0] += object * 3;
            return vertex(result);
          };
          const [a, b, c, d] = [point(0, 0), point(1, 0), point(1, 1), point(0, 1)];
          faces.push(...(flip ? [[a, c, b], [a, d, c]] : [[a, b, c], [a, c, d]]));
        }
      }
    }
  }
  rows.push(...vertices.slice(-indices.size).map(([x, y, z]) => `v ${x} ${y} ${z}`));
  rows.push(...faces.slice(-12 * cells * cells).map(face => `f ${face.join(" ")}`));
}
const large = Buffer.from([...rows, ""].join("\n"));
assert(large.length <= 3_000_000, "the cancellation fixture stays below 3 MB");

const cancelButton = page => page.getByRole("button", { name: /^(?:Cancel|Abbrechen)\b/u });
const taskRows = page => page.locator("[data-semio-task-manager-task][data-semio-task-manager-lane=\"documentTransfer\"]");
const mountedObjectCount = page => page.locator(shape).evaluateAll(([host]) => {
  const rows = host?.dataset.instancesJson;
  return rows ? JSON.parse(rows).length : null;
});
const importDiagnostics = page => page.evaluate(() => {
  const visible = element => {
    const style = getComputedStyle(element);
    const rect = element.getBoundingClientRect();
    return style.display !== "none" && style.visibility !== "hidden" && rect.width > 0 && rect.height > 0;
  };
  const operations = [...document.querySelectorAll('[id^="framework.operation."]')].map(element => ({ id: element.id, text: (element.textContent ?? "").trim().slice(0, 300), visible: visible(element) }));
  const notices = [...document.querySelectorAll('[role="alert"], [role="status"]')].filter(visible).map(element => (element.textContent ?? "").trim().slice(0, 500));
  const cancelButtons = [...document.querySelectorAll("button")].filter(button => /^(?:Cancel|Abbrechen)\b/u.test((button.textContent ?? "").trim())).map(button => ({ text: (button.textContent ?? "").trim(), visible: visible(button), disabled: button.disabled }));
  const files = [...document.querySelectorAll('input[type="file"]')].map(input => ({ name: input.files?.[0]?.name ?? null, size: input.files?.[0]?.size ?? null, count: input.files?.length ?? 0 }));
  return { operations, notices, cancelButtons, files, pickerEvents: window.__cadPickerEvents ?? [], trace: window.__cadImportTrace ?? [], bodyTail: (document.body?.innerText ?? "").slice(-2500) };
});
async function openTaskManager(page) {
  const toggle = page.getByRole("button", { name: /^(?:Tasks|Aufgaben)$/u });
  await toggle.waitFor({ state: "visible", timeout: 10000 });
  await toggle.click();
  await page.locator("[data-semio-task-manager-window]").waitFor({ state: "visible", timeout: 10000 });
}

async function waitForTransferTask(s, name, before, milliseconds = 10000) {
  const rows = taskRows(s.page);
  const deadline = Date.now() + milliseconds;
  while (Date.now() < deadline) {
    const matching = rows.filter({ hasText: name }).first();
    if (await matching.isVisible().catch(() => false)) {
      const progress = await matching.locator("[data-semio-task-manager-progress]").getAttribute("data-semio-task-manager-progress");
      const cancel = matching.locator("[data-semio-task-manager-cancel]");
      assert(await cancel.isVisible(), `transfer task ${name} has a visible Cancel control`);
      assert(await cancel.isEnabled(), `transfer task ${name} can be cancelled`);
      return { row: matching, cancel, progress, state: await matching.getAttribute("data-semio-task-manager-state") };
    }
    const count = await mountedObjectCount(s.page);
    if (count !== null && count > before.length) throw new Error(`the scene committed before its Tasks transfer row appeared (${before.length} to ${count} objects)`);
    await sleep(20);
  }
  throw new Error(`the Tasks window never exposed the named ${name} documentTransfer row; diagnostics=${JSON.stringify(await importDiagnostics(s.page))}`);
}

async function waitForTransferProgress(task, milliseconds = 10000) {
  const deadline = Date.now() + milliseconds;
  while (Date.now() < deadline) {
    if (!await task.row.isVisible().catch(() => false)) throw new Error("the document transfer finished before a positive progress tick");
    const value = Number(await task.row.locator("[data-semio-task-manager-progress]").getAttribute("data-semio-task-manager-progress"));
    if (Number.isFinite(value) && value > 0) return value;
    await sleep(20);
  }
  throw new Error("the named document transfer never exposed positive byte progress");
}

const beginImportTrace = page => page.evaluate(() => {
  const trace = [];
  window.__cadImportTrace = trace;
  const sample = () => {
    const buttons = [...document.querySelectorAll("button")].filter(button => /^(?:Cancel|Abbrechen)\b/u.test((button.textContent ?? "").trim()));
    const operations = [...document.querySelectorAll('[id^="framework.operation."]')].map(element => ({ id: element.id, text: (element.textContent ?? "").trim().slice(0, 120) }));
    const files = [...document.querySelectorAll('input[type="file"]')].map(input => ({ name: input.files?.[0]?.name ?? null, size: input.files?.[0]?.size ?? null, count: input.files?.length ?? 0 }));
    const row = { ms: Math.round(performance.now()), operations, buttons: buttons.map(button => ({ text: (button.textContent ?? "").trim(), disabled: button.disabled })), files };
    if (trace.length < 120 && JSON.stringify(trace.at(-1)) !== JSON.stringify(row)) trace.push(row);
  };
  sample();
  const observer = new MutationObserver(sample);
  observer.observe(document.documentElement, { subtree: true, childList: true, attributes: true, characterData: true });
  window.__cadImportTraceTimer = setInterval(sample, 100);
});
const recordImportPhase = (page, phase) => page.evaluate(phase => {
  window.__cadImportTrace?.push({ ms: Math.round(performance.now()), phase });
}, phase);

async function chooseFilePath(s, name, path) {
  await beginImportTrace(s.page);
  await recordImportPhase(s.page, "before-import-command-click");
  const [chooser] = await Promise.all([
    s.page.waitForEvent("filechooser", { timeout: 15000 }),
    s.interaction("Import CAD File"),
  ]);
  const input = await chooser.element();
  await input.evaluate(element => {
    element.__cadPickerEvents = [];
    for (const type of ["input", "change", "cancel"]) element.addEventListener(type, event => element.__cadPickerEvents.push({ type, trusted: event.isTrusted, connected: element.isConnected, name: element.files?.[0]?.name ?? null, size: element.files?.[0]?.size ?? null, count: element.files?.length ?? 0 }), true);
  });
  await recordImportPhase(s.page, "file-chooser-opened");
  await chooser.setFiles(path);
  const deadline = Date.now() + 10000;
  let events = [];
  while (Date.now() < deadline) {
    events = await input.evaluate(element => element.__cadPickerEvents ?? []).catch(() => []);
    if (events.some(event => event.type === "change")) break;
    await sleep(20);
  }
  await s.page.evaluate(events => { window.__cadPickerEvents = events; }, events);
  assert(events.some(event => event.type === "input"), `path-based file selection dispatches input: ${JSON.stringify(events)}`);
  assert(events.some(event => event.type === "change"), `path-based file selection dispatches change: ${JSON.stringify(events)}`);
  await recordImportPhase(s.page, `native-file-selected:${name}`);
  return events;
}

async function writePickerFixtures(includeLarge, includeScene) {
  const generated = join(dirname(fileURLToPath(import.meta.url)), "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "cad-import-cancel-"));
  const small = join(directory, "picker-control-cube.obj");
  const larger = join(directory, "accepted-cancel-fixture.obj");
  const scene = join(directory, "copy.json");
  await writeFile(small, cube);
  if (includeLarge) await writeFile(larger, large);
  let sceneBytes = 0;
  if (includeScene) {
    const full = JSON.parse(await readFile(join(dirname(fileURLToPath(import.meta.url)), "full-copy-500.json"), "utf8"));
    const shapeModel = full.models.find(model => model.id === "spatial.shape")?.semioModel;
    assert(shapeModel && shapeModel.elements.length >= 400, "the checked-in scene fixture carries at least 400 Shape elements");
    shapeModel.elements = shapeModel.elements.slice(0, 400);
    const copy = Buffer.from(JSON.stringify(full));
    sceneBytes = copy.length;
    await writeFile(scene, copy);
  }
  return { directory, small, larger, scene, sceneBytes };
}

async function removePickerFixtures(files) {
  await rm(files.directory, { recursive: true, force: true });
  await rmdir(dirname(files.directory)).catch(() => {});
}

async function waitForVisibleCancel(s, before, milliseconds = 30000) {
  const button = cancelButton(s.page);
  const deadline = Date.now() + milliseconds;
  while (Date.now() < deadline) {
    if (await button.isVisible().catch(() => false)) {
      assert(await button.isEnabled(), "the visible Cancel control is enabled");
      return button;
    }
    const count = await mountedObjectCount(s.page);
    if (count !== null && count > before.length) throw new Error(`the file completed before the visible Cancel control appeared (${before.length} to ${count} objects)`);
    await sleep(50);
  }
  const diagnostic = await importDiagnostics(s.page);
  throw new Error(`the accepted file never exposed a visible Cancel control; mounted objects=${await mountedObjectCount(s.page)}; import UI=${JSON.stringify(diagnostic)}`);
}

async function waitForCancelToSettle(s, milliseconds = 30000) {
  const button = cancelButton(s.page);
  const deadline = Date.now() + milliseconds;
  while (Date.now() < deadline) {
    if (!await button.isVisible().catch(() => false) && (await mountedObjectCount(s.page)) !== null) return;
    await sleep(50);
  }
  throw new Error("the visible Cancel control stayed active after cancellation");
}

async function waitForCount(s, count, milliseconds = 60000) {
  const deadline = Date.now() + milliseconds;
  while (Date.now() < deadline) {
    if (await mountedObjectCount(s.page) === count) return await s.snap();
    await sleep(100);
  }
  return null;
}

if (url === "--fixture-only") {
  if (scenario === "scene") {
    const pickerFiles = await writePickerFixtures(false, true);
    try {
      assert.equal(pickerFiles.sceneBytes, 422252, "the sliced 400-Shape scene matches the previously accepted payload size");
      console.log(JSON.stringify({ result: "scene-fixture-passed", bytes: pickerFiles.sceneBytes, objects: 400 }));
    } finally {
      await removePickerFixtures(pickerFiles);
    }
    process.exit(0);
  }
  const fixtureLines = large.toString("utf8").split("\n");
  const grouped = [];
  for (const line of fixtureLines) {
    if (line.startsWith("o ")) grouped.push({ vertices: 0, faces: 0 });
    else if (line.startsWith("v ")) grouped.at(-1).vertices++;
    else if (line.startsWith("f ")) grouped.at(-1).faces++;
  }
  const verticesPerObject = 6 * (cells + 1) ** 2 - 12 * (cells + 1) + 8;
  assert.equal(fixtureLines.filter(line => line.startsWith("o ")).length, objectCount);
  assert.equal(fixtureLines.filter(line => line.startsWith("v ")).length, vertices.length);
  assert.equal(fixtureLines.filter(line => line.startsWith("f ")).length, objectCount * 12 * cells * cells);
  assert(grouped.every(group => group.vertices === verticesPerObject && group.faces === 12 * cells * cells));
  assert(faces.every(face => face.every(index => index > 0 && index <= vertices.length)));
  console.log(JSON.stringify({ result: "fixture-passed", bytes: large.length, objects: objectCount, vertices: vertices.length, faces: faces.length }));
  process.exit(0);
}
const pickerFiles = await writePickerFixtures(scenario === "obj" || scenario === "verify", scenario === "scene");
let s;
try {
  s = await session(url);
  await s.open();
  const initial = await s.snap();
  let before = initial;
  let controlEvents = [];
  let controlObject = null;
  if (scenario === "obj") {
    controlEvents = await chooseFilePath(s, "picker-control-cube.obj", pickerFiles.small);
    const controlSnapshot = await waitForCount(s, initial.length + 1, 15000);
    assert(controlSnapshot, "the same native picker route imports the small control OBJ");
    const initialIds = new Set(initial.map(row => row.id));
    const controlAdded = controlSnapshot.filter(row => !initialIds.has(row.id));
    assert.equal(controlAdded.length, 1, "the control picker adds exactly one object");
    assert(controlAdded[0].geometry, "the control picker object has geometry");
    controlObject = controlAdded[0];
    await sleep(1000);
    await s.reload();
    assert.deepEqual(await s.snap(), controlSnapshot, "the control geometry is persisted before the second picker request");
    before = await s.snap();
  }
  if (scenario === "scene") await openTaskManager(s.page);
  const targetName = scenario === "scene" ? "copy.json" : "accepted-cancel-fixture.obj";
  const targetPath = scenario === "scene" ? pickerFiles.scene : pickerFiles.larger;
  const targetBytes = scenario === "scene" ? pickerFiles.sceneBytes : large.length;
  const pickerName = scenario === "scene" ? "copy.json" : targetName;
  const requireActiveRead = scenario === "scene" && process.env.CAD_CANCEL_WAIT_PROGRESS === "1";
  if (requireActiveRead) await s.page.evaluate(installActiveCancelReadProbe, { name: pickerName, bytes: targetBytes });
  const largeEvents = await chooseFilePath(s, pickerName, targetPath);
  if (scenario === "verify") {
    const imported = await waitForCount(s, initial.length + objectCount, 60000);
    assert(imported, `the realistic multipart OBJ imports all ${objectCount} objects`);
    const initialIds = new Set(initial.map(row => row.id));
    const added = imported.filter(row => !initialIds.has(row.id));
    assert.equal(added.length, objectCount, "the import adds exactly 99 distinct OBJ objects");
    assert.equal(new Set(added.map(row => row.id)).size, objectCount, "each imported OBJ object has a unique ID");
    assert(added.every(row => row.geometry), "every imported object has nonempty geometry");
    await sleep(1000);
    await s.reload();
    assert.deepEqual(await s.snap(), imported, "the realistic multipart OBJ import persists and reloads exactly");
    assert.deepEqual(s.logs, [], "the browser reports no console or page errors");
    console.log(JSON.stringify({ result: "import-verify-passed", objects: added.length, bytes: targetBytes, geometryCount: added.filter(row => row.geometry).length, eventTypes: largeEvents.map(event => event.type) }));
    await s.close();
    s = undefined;
    await close();
    await removePickerFixtures(pickerFiles);
    process.exit(0);
  }
  const task = scenario === "scene" ? await waitForTransferTask(s, pickerName, before) : null;
  const taskProgress = requireActiveRead ? await waitForTransferProgress(task) : task?.progress ?? null;
  if (requireActiveRead) {
    assert(taskProgress < targetBytes, "The selected file reports partial byte progress");
    await s.page.waitForFunction(() => window.__cadActiveCancel.trace.includes("held"));
    await task.row.evaluate(row => window.__cadActiveCancel.watchTask(row));
  }
  const active = task?.cancel ?? await waitForVisibleCancel(s, before);
  const acceptedTrace = await importDiagnostics(s.page);
  const activeControl = await active.evaluate(button => ({
    label: button.getAttribute("aria-label"),
    text: (button.textContent ?? "").trim(),
    disabled: button.hasAttribute("disabled"),
  }));
  await active.click();
  if (scenario === "scene") await task.row.waitFor({ state: "detached", timeout: 10000 });
  else await waitForCancelToSettle(s);
  const activeCancelTrace = requireActiveRead ? await s.page.evaluate(() => [...window.__cadActiveCancel.trace, "detached"]) : null;
  if (activeCancelTrace) assertActiveCancelOrder(activeCancelTrace);
  await sleep(500);
  assert.deepEqual(await s.snap(), before, "cancelling the accepted file leaves the full model snapshot unchanged");
  await sleep(1000);
  assert.deepEqual(await s.snap(), before, "the cancelled operation does not publish late geometry");

  const retryEvents = await chooseFilePath(s, "after-cancel-fixture.obj", pickerFiles.small);
  const final = await waitForCount(s, before.length + 1);
  assert(final, "a small import completes after the cancellation");
  const priorById = new Map(before.map(row => [row.id, row]));
  assert.deepEqual(final.filter(row => priorById.has(row.id)), before, "pre-existing objects retain their exact state");
  const added = final.filter(row => !priorById.has(row.id));
  assert.equal(added.length, 1, "only the following one-object import is published");
  assert(added[0].geometry, "the following imported object has geometry");
  await sleep(1500);
  assert.deepEqual(await s.snap(), final, "no cancelled-file result arrives after the next import");
  assert.deepEqual(s.logs, [], "the browser reports no console or page errors");
  console.log(JSON.stringify({ result: "passed", scenario, initialObjects: initial.length, baselineObjects: before.length, finalObjects: final.length, cancelledFixtureBytes: targetBytes, controlObject, controlEvents, largeEvents, retryEvents, activeCancelControl: activeControl, transferTask: task ? { progress: taskProgress, state: task.state } : null, activeCancelTrace, acceptedTrace }));
} finally {
  await s?.close();
  await close();
  await removePickerFixtures(pickerFiles);
}
