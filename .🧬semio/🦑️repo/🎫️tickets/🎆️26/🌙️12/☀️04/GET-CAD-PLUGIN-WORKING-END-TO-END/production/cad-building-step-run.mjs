/** 🏢️ Tests the packed Building STEP profile through the actual CAD file picker and Inspector. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { artifactObjectRowSelector } from "../cad-materials-plane-ui.mjs";
import { buildingStepCases, buildingStepFixture } from "./cad-building-step-fixture.mjs";
import { cadExtensionActivationRoutes } from "./cad-extension-runtime-evidence.mjs";
import { close, session, sleep } from "./checks-lib.mjs";

const [site, expectedRelease = process.env.CAD_EXPECTED_RELEASE, diagnostic] = process.argv.slice(2);
assert.ok(diagnostic === undefined || diagnostic === "--picker-routing", "Unknown Building STEP gate option");
const pickerOnly = diagnostic === "--picker-routing";
assert.ok(site && /^[0-9a-f]{12}$/u.test(expectedRelease ?? ""), "Pass the candidate URL and exact release ID");
const url = new URL("/?plugin=cad&role=editor&example=default", site);
const evidence = { release: expectedRelease, mode: pickerOnly ? "picker-routing" : "building-profile", cases: [] };
const responses = [];
const extension = { directory: "🏢️cad-extension-aec-building", file: "semio_s_plugin_cad_aec_building_component.js" };
let phase = "open exact CAD release";
let cad;

const viewportFor = (page, pane) => page.locator("#cad-play-" + pane + " .semio-world-3d-host[data-instances-json]:visible");
const paneIds = view => view.evaluateAll(([host]) => host ? JSON.parse(host.dataset.instancesJson).map(row => row.id).sort() : null);
const selection = view => view.evaluateAll(([host]) => host ? JSON.parse(host.dataset.selectionJson ?? "{}").selectedIds ?? [] : null);
async function until(read, accepts, label, timeout = 20000) {
  const stop = Date.now() + timeout;
  let observed;
  do {
    observed = await read();
    if (accepts(observed)) return observed;
    await sleep(120);
  } while (Date.now() < stop);
  assert.fail(label + ": " + JSON.stringify(observed)?.slice(0, 1000));
}

async function activatePane(page, pane) {
  const id = "cad-play-" + pane;
  const dock = page.locator('[data-slot="mode-dock-tabs"] [data-slot="mode-dock-tab"][data-window-id="' + id + '"]:visible');
  if (await dock.getAttribute("data-active") !== "true") {
    await dock.getByRole("tab", { name: pane === "building" ? "Building" : "Shape", exact: true }).click();
  }
  await dock.getByRole("tab", { selected: true }).waitFor({ state: "visible" });
  const scene = viewportFor(page, pane);
  await scene.waitFor({ state: "visible" });
  return scene;
}

async function openPanel(page, tab) {
  const id = "framework.panel." + tab;
  const panel = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="' + id + '"]:visible');
  if (!await panel.isVisible()) await page.locator('[data-slot="panel-tab-button"][id="' + id + '"]:visible').click();
  await panel.waitFor({ state: "visible" });
  return panel;
}

async function importStep(cad, test, file) {
  const { page } = cad;
  const id = "cad-play-" + test.pane;
  await page.evaluate(viewportId => {
    window.cadStepImportClick = null;
    window.cadStepImportWindow = viewportId;
  }, id);
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser", { timeout: 30000 }),
    cad.interaction("Import CAD File", id),
  ]);
  const receipt = await page.evaluate(() => window.cadStepImportClick);
  assert.deepEqual(receipt, { trusted: true, window: id }, "The addressed File Import control must receive a trusted click");
  const input = chooser.element();
  await input.evaluate(node => {
    node.addEventListener("change", () => {
      node.cadStepPicked = { count: node.files?.length, name: node.files?.[0]?.name, bytes: node.files?.[0]?.size };
    }, { capture: true, once: true });
  });
  await chooser.setFiles(file);
  const picked = await input.evaluate(node => node.cadStepPicked);
  assert.deepEqual(picked, { count: 1, name: file.name, bytes: file.buffer.length });
  return { ...receipt, picked };
}

async function revealArtifactRow(panel, objectId) {
  const row = panel.locator(artifactObjectRowSelector(objectId));
  if (!await row.isVisible()) {
    const viewport = panel.locator('[data-slot="scroll-area-viewport"]:visible').first();
    await viewport.hover();
    const page = panel.page();
    await page.mouse.wheel(0, -12000);
    for (let step = 0; step < 20 && !await row.isVisible(); step++) {
      await sleep(200);
      if (!await row.isVisible()) await page.mouse.wheel(0, 300);
    }
  }
  await row.waitFor({ state: "visible" });
  assert.equal(await row.count(), 1);
  return row;
}

const textOf = node => node.evaluateAll(([element]) => element?.textContent?.trim() ?? null);
async function inspectObject(page, scene, test, objectId, result) {
  const artifact = await openPanel(page, "artifact");
  const row = await revealArtifactRow(artifact, objectId);
  result.artifact = {
    key: await row.getAttribute("data-ui-node-key"),
    label: await textOf(row.locator('[data-slot="tree-label"]')),
    typology: await textOf(row.locator('[data-slot="tree-description"]')),
  };
  assert.deepEqual(result.artifact, { key: objectId, label: test.label, typology: test.typology });
  await row.focus();
  assert.ok(await row.evaluate(node => node.ownerDocument.activeElement === node), "Exact Artifact row can receive keyboard focus");
  await row.press("Enter");
  await until(() => selection(scene), ids => ids?.length === 1 && ids[0] === objectId, "Artifact selection did not reach the addressed window");
  result.artifact.selected = await until(() => row.getAttribute("aria-selected"), value => value === "true", "The exact Artifact row is not aria-selected");

  const inspector = await openPanel(page, "inspection");
  const field = key => inspector.locator('[data-ui-node-key="cad-play-inspector.object.' + key + '"]');
  const name = field("label.input");
  const typology = field("typology").locator('[data-slot="tree-description"]');
  const layer = field("layer.select");
  result.inspector = {
    name: await until(() => name.evaluateAll(([node]) => node?.value ?? null), value => value === test.label, "Inspector name did not match the STEP part"),
    typology: await until(() => textOf(typology), value => value === test.typology, "Inspector typology did not match the active profile"),
    layer: await until(() => layer.evaluateAll(([node]) => node instanceof HTMLSelectElement
      ? node.selectedOptions[0]?.textContent?.trim() ?? null
      : node?.textContent?.trim() ?? null), value => value === test.layer, "Inspector layer did not preserve the file layer"),
  };
  assert.deepEqual(await selection(scene), [objectId], "Inspector still describes the exact imported object");
}

try {
  cad = await session(url.href, undefined, { locale: "en-US" });
  const { page, context } = cad;
  await context.addInitScript(() => {
    localStorage.setItem("ui.chrome.locale", "en");
    window.addEventListener("click", event => {
      if (!event.isTrusted || !window.cadStepImportWindow) return;
      const action = event.composedPath().find(node => node instanceof Element && node.getAttribute("title") === "Import CAD File");
      if (!action?.closest('[data-slot="window-action-pane"]')) return;
      window.cadStepImportClick = {
        trusted: event.isTrusted,
        window: action.closest("#" + window.cadStepImportWindow)?.id ?? null,
      };
    }, true);
  });
  page.setDefaultTimeout(12000);
  page.on("response", response => responses.push({ url: response.url(), status: response.status(), method: response.request().method() }));
  const index = await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert.equal(index?.status(), 200);
  evidence.indexSha256 = createHash("sha256").update(await index.body()).digest("hex");
  if (process.env.CAD_EXPECTED_INDEX_SHA256) assert.equal(evidence.indexSha256, process.env.CAD_EXPECTED_INDEX_SHA256);
  const manifest = await context.request.get(new URL("/semio-site.json", url).href);
  assert.ok(manifest.ok());
  assert.equal((await manifest.json()).release, expectedRelease);
  evidence.manifestSha256 = createHash("sha256").update(await manifest.body()).digest("hex");
  if (process.env.CAD_EXPECTED_PACKED_SHA256) assert.equal(evidence.manifestSha256, process.env.CAD_EXPECTED_PACKED_SHA256);
  await viewportFor(page, "shape").waitFor({ state: "visible", timeout: 120000 });
  if (!pickerOnly) {
    evidence.nativeBuildingRoutes = await until(
      () => cadExtensionActivationRoutes(responses, url.origin, expectedRelease, extension),
      hits => hits.some(route => route.endsWith("/🔣️.json")),
      "CAD boot did not fetch the scoped Building extension descriptor", 35000,
    );
  }

  for (const test of buildingStepCases) {
    phase = test.id;
    const scene = await activatePane(page, test.pane);
    const before = await paneIds(scene);
    const file = await buildingStepFixture(test);
    const result = { ...test, previousCount: before.length, bytes: file.buffer.length };
    evidence.cases.push(result);
    result.picker = await importStep(cad, test, file);
    const after = await until(() => paneIds(scene), ids => ids?.length === before.length + 1 && before.every(id => ids.includes(id)), "STEP did not add exactly one solid to the addressed pane", 90000);
    result.id = after.find(id => !before.includes(id));
    if (!pickerOnly) await inspectObject(page, scene, test, result.id, result);
  }
  assert.deepEqual(cad.logs.filter(line => /^pageerror|page crashed|guest-panic|actor-trapped|memory access out of bounds/iu.test(line)), []);
} catch (error) {
  evidence.failure = { phase, error: error.message };
  process.exitCode = 1;
} finally {
  evidence.logs = cad?.logs ?? [];
  console.log(JSON.stringify(evidence));
  await cad?.close();
  await close();
}
