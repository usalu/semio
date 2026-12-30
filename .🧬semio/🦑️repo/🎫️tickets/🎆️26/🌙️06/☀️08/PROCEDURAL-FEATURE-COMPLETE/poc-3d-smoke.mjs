import assert from "node:assert/strict";
import { readFile, realpath, stat } from "node:fs/promises";
import { extname, resolve } from "node:path";
import { chromium, firefox, webkit, expect, errors as browserErrors } from "@playwright/test";
import { PNG } from "pngjs";
import { editorTransferTrace, publishBrowserProof } from "./browser-proof.mjs";
import { parseNativeOriginArgsV1 } from "./native-origin-routing.mjs";
import { openNativeOriginV1 } from "./poc-native-origin-server.mjs";
import { openParentControlledPageV1 } from "./poc-native-root-controller.mjs";
import { inspectNativeCapabilitiesV1, launchNativeBrowserV1, nativeBrowserSuffixV1, parseNativeBrowserArgsV1 } from "./poc-native-browser.mjs";
import filletScene from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🔬️box-fillet-scene/🔣️.json" with { type: "json" };
import workflowFixture from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🎬️workflows/🔣️.json" with { type: "json" };

const [, , directory, ...args] = process.argv;
const browserOptions = parseNativeBrowserArgsV1(args);
const { mount, pagesRoot, flags } = parseNativeOriginArgsV1(browserOptions.flags);
const { engine } = browserOptions;
assert(directory && flags.every((flag) => ["--initial-example", "--viewport-selection"].includes(flag)), "Pass the checked site and supported browser, mount or scenario options.");
assert((await stat(resolve(directory, "🔣️site.json"))).isFile(), "Pass an assembled Procedural site.");
const root = await realpath(directory);
const parent = pagesRoot === null ? null : await realpath(pagesRoot);
const transfer = editorTransferTrace(root);
const suffix = nativeBrowserSuffixV1(engine) + (parent ? "-mounted" : "");
const publish = (files) => publishBrowserProof(root, suffix === "" ? files : Object.fromEntries(Object.entries(files).map(([name, value]) => {
  const extension = extname(name);
  return [`${name.slice(0, -extension.length)}${suffix}${extension}`, value];
})));
const origin = await openNativeOriginV1({ root, pagesRoot: parent, mount }, transfer);
const { url } = origin;
let launch;
try {
  console.log(`Launching ${engine} for the native 3D browser check.`);
  launch = await launchNativeBrowserV1(engine, { engines: { chromium, firefox, webkit }, generated: resolve(import.meta.dirname, "🗑️generated") });
  const { browser } = launch;
  const context = await browser.newContext({ locale: "en-US" });
  const page = await context.newPage();
  const errors = [], parentErrors = [];
  const traceStart = performance.now();
  let action = "open start page";
  const stamp = () => `${Math.round(performance.now() - traceStart)} ms [${action}]`;
  const mark = (next) => {
    action = next;
    console.log(stamp());
  };
  const recordError = (error) => {
    const lane = parent && !new URL(page.url()).pathname.startsWith(mount) ? parentErrors : errors;
    lane.push(`${stamp()} ${error}`);
  };
  page.on("pageerror", error => recordError(error.message));
  page.on("console", message => { if (message.type() === "error") recordError(message.text()); });
  page.on("response", response => { if (response.status() >= 400) recordError(response.status() + " " + response.url()); });
  page.on("requestfailed", request => recordError(request.url() + " " + request.failure()?.errorText));
  try {
    console.log(stamp());
    if (parent) {
      const parentListing = JSON.parse(await readFile(resolve(parent, "🔣️site.json"), "utf8"));
      const mountProof = await openParentControlledPageV1(page, { url, mount, stageFile: origin.stageFile });
      const evidence = await publish({ "3d-parent-worker.json": JSON.stringify({ ...mountProof, parentBuild: parentListing.build, parentErrors: parentErrors.slice(0, 30) }) + "\n" });
      console.log("The parent-controlled candidate used its exact document, JavaScript and CSS.", evidence);
    } else assert.equal((await page.goto(url.href)).status(), 200);
    const capabilities = await inspectNativeCapabilitiesV1(page);
    const open3d = page.getByRole("link", { name: "Open Procedural 3D" });
      const examplePicker = page.locator('[id="playground.navbar.fixture"]');
      const graph = page.getByRole("application").and(page.locator("[data-host-snapshot-json]:visible"));
      const snapshot = () => graph.evaluate((element) => JSON.parse(element.getAttribute("data-host-snapshot-json")));
      const widgets = async () => (await snapshot()).widgets.map((widget) => widget.id);
      const expectExample = async (id) => {
        const fixture = workflowFixture.examples.find((example) => example.id === id);
        assert(fixture, `The workflow fixture declares ${id}.`);
        await expect(graph).toHaveCount(1, { timeout: 60_000 });
        await expect.poll(async () => (await widgets()).sort(), { timeout: 120_000, message: `The ${id} document must replace the active graph` }).toEqual([...fixture.widgets].sort());
        return fixture;
      };
      const selectExample = async (name) => {
        await examplePicker.click({ timeout: 60_000 });
        await page.getByRole("option", { name }).click();
      };
      const preview = page.getByRole("application", { name: "3D preview canvas" });
      const sceneHost = page.locator(".semio-world-3d-host[data-meshes-json][data-instances-json]:visible");
      const expectSolid = async () => {
        await preview.waitFor({ timeout: 120_000 });
        assert((await preview.boundingBox())?.width > 0, "The 3D preview has a visible viewport.");
        await expect.poll(() => sceneHost.evaluateAll((hosts) => hosts.some((host) => {
          const meshes = JSON.parse(host.getAttribute("data-meshes-json"));
          const instances = JSON.parse(host.getAttribute("data-instances-json"));
          return meshes.some((mesh) =>
            mesh.role === "solid" && mesh.data?.positions?.length >= 9 &&
            mesh.data?.indices?.length >= 3 && instances.some((instance) => instance.meshId === mesh.id));
        })), { timeout: 120_000 }).toBe(true);
      };
      const threeStart = performance.now();
      mark("open 3D editor");
      await open3d.click();
      await examplePicker.waitFor({ timeout: 60_000 });
      assert(new URL(page.url()).pathname.startsWith(mount), "The editor must stay inside its deployment mount.");
      const chrome = { engine, version: browser.version(), capabilities, elapsedMs: Math.round(performance.now() - threeStart), ...transfer.summary() };
      const initialExample = flags.includes("--initial-example");
      const artifact = page.locator('[id="framework.panel.artifact"]');
      if (initialExample) {
        mark("evaluate the initial Hexagonal Mushroom Column");
        await artifact.click();
        await expectExample("hexagonal-mushroom-column");
        const graphMs = Math.round(performance.now() - threeStart);
        await expectSolid();
        const solidMs = Math.round(performance.now() - threeStart);
        assert.deepEqual(errors, []);
        const initialEvidence = await publish({
          "3d-cold-initial.png": await preview.screenshot(),
          "3d-cold-initial.json": JSON.stringify({ fixture: "hexagonal-mushroom-column", chrome, graphMs, solidMs, ...transfer.summary() }) + "\n",
          "3d-cold-initial-responses.json": JSON.stringify(transfer.files(), null, 2) + "\n",
        });
        console.log("The initial 3D example evaluated a visible instanced solid.", initialEvidence);
      }
      await examplePicker.click({ timeout: 60_000 });
      console.log("Examples:", await page.getByRole("option").allTextContents());
      mark("select Mesh Workbench");
      await page.getByRole("option", { name: /^Mesh Workbench$/i }).click();
      if (!initialExample) await artifact.click();
      const workbenchFixture = await expectExample("mesh-workbench");
      const statuses = () => graph.evaluate((element, ids) => {
        const status = JSON.parse(element.getAttribute("data-status-json") ?? "{}");
        return ids.map((id) => status[id]?.status ?? null);
      }, workbenchFixture.widgets);
      await expect.poll(statuses, { timeout: 120_000, message: "All Mesh Workbench widgets must evaluate" }).toEqual(workbenchFixture.widgets.map(() => "ok"));
      await expectSolid();
      assert.deepEqual(errors, []);
      const meshMs = Math.round(performance.now() - threeStart);
      const workbench = await page.screenshot();
      mark("orbit the Mesh Workbench viewport");
      const world = sceneHost.filter({ has: page.locator("canvas") });
      await expect(world).toHaveCount(1, { timeout: 60_000 });
      const viewport = world.locator("canvas").first();
      const camera = () => world.evaluate((host) => JSON.parse(host.getAttribute("data-viewport-camera-json")));
      await viewport.scrollIntoViewIfNeeded();
      const beforeOrbit = await camera();
      const box = await viewport.boundingBox();
      assert(box && box.width > 40 && box.height > 40, "The viewport canvas supports a pointer orbit.");
      const [x, y] = [box.x + box.width * 0.38, box.y + box.height * 0.48];
      await page.mouse.move(x, y);
      const beforeOrbitImage = await viewport.screenshot();
      await page.mouse.down({ button: "right" });
      try {
        await page.mouse.move(x + box.width * 0.2, y + box.height * 0.13, { steps: 12 });
      } finally {
        await page.mouse.up({ button: "right" });
      }
      await page.mouse.move(x, y);
      await expect.poll(async () => {
        const pose = await camera();
        return Math.hypot(...pose.position.map((value, index) => value - beforeOrbit.position[index]));
      }, { timeout: 20_000, message: "The right-button drag must move the live camera" }).toBeGreaterThan(workflowFixture.tolerance);
      const afterOrbit = await camera();
      const orbitTargetShift = Math.hypot(...afterOrbit.target.map((value, index) => value - beforeOrbit.target[index]));
      assert(orbitTargetShift <= workflowFixture.tolerance, "An orbit must preserve the camera target.");
      const afterOrbitImage = await viewport.screenshot();
      const firstPaint = PNG.sync.read(beforeOrbitImage);
      const orbitPaint = PNG.sync.read(afterOrbitImage);
      assert.deepEqual([orbitPaint.width, orbitPaint.height], [firstPaint.width, firstPaint.height]);
      let changedPixels = 0;
      for (let offset = 0; offset < firstPaint.data.length; offset += 4) {
        const red = Math.abs(firstPaint.data[offset] - orbitPaint.data[offset]);
        const green = Math.abs(firstPaint.data[offset + 1] - orbitPaint.data[offset + 1]);
        const blue = Math.abs(firstPaint.data[offset + 2] - orbitPaint.data[offset + 2]);
        if (Math.max(red, green, blue) > 12) changedPixels++;
      }
      assert(changedPixels > firstPaint.width * firstPaint.height / 1000, "Orbit must change the painted canvas.");
      assert.deepEqual(errors, []);
      const orbitEvidence = await publish({
        "3d-orbit-before.png": beforeOrbitImage, "3d-orbit-after.png": afterOrbitImage,
        "3d-orbit.json": JSON.stringify({ before: beforeOrbit, after: afterOrbit, changedPixels, orbitTargetShift }) + "\n",
      });
      console.log("The right-button drag moved the real viewport camera and changed its painted pixels.", orbitEvidence);
      console.log(`3D editor evaluated the Mesh Workbench and displayed its visible viewport in ${meshMs} ms`);
      mark("select Box Fillet Preview");
      await selectExample(/^Box Fillet Preview$/i);
      await expectExample("box-fillet-preview");
      const sizeRow = page.locator('[data-ui-node-key="n:size"]:visible');
      if (!await sizeRow.isVisible()) await page.locator('[id="framework.panel.artifact"]').click();
      const filletExtents = async () => {
        const scenes = await sceneHost.evaluateAll((hosts) => hosts.map((host) => ({
          meshes: JSON.parse(host.getAttribute("data-meshes-json")),
          instances: JSON.parse(host.getAttribute("data-instances-json")),
        })));
        const coordinates = (value, key = "") => Array.isArray(value)
          ? /position|edge|line|point/iu.test(key) && value.length >= 6 && value.length % 3 === 0 && value.every((item) => typeof item === "number" && Number.isFinite(item))
            ? [value] : value.flatMap((item) => coordinates(item, key))
          : value !== null && typeof value === "object" ? Object.entries(value).flatMap(([name, item]) => coordinates(item, name)) : [];
        return scenes.map((scene) => {
          const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
          for (const instance of scene.instances) {
            if (!instance.id.startsWith(`${workflowFixture.generate.node}@`)) continue;
            const mesh = scene.meshes.find((candidate) => candidate.id === instance.meshId);
            for (const values of coordinates(mesh?.data)) values.forEach((value, index) => {
              const axis = index % 3;
              const placed = value * (instance.scale?.[axis] ?? 1) + (instance.position?.[axis] ?? 0);
              min[axis] = Math.min(min[axis], placed);
              max[axis] = Math.max(max[axis], placed);
            });
          }
          return min.every(Number.isFinite) ? max.map((value, axis) => value - min[axis]).sort((a, b) => a - b) : null;
        });
      };
      const expectFilletExtents = async (expected) => {
        const sorted = [...expected].sort((a, b) => a - b);
        await expect.poll(async () => (await filletExtents()).some((extents) => extents && sorted.every((value, axis) => Math.abs(value - extents[axis]) <= workflowFixture.tolerance)), { timeout: 120_000 }).toBe(true);
      };
      await expectFilletExtents(workflowFixture.generate.initial);
      await sizeRow.click({ timeout: 120_000 });
      await page.locator('[id="framework.panel.inspection"]').click();
      const size = page.getByRole("slider", { name: "Value", exact: true });
      const sizeValue = () => size.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
      await expect.poll(sizeValue).toBe("2");
      mark("set Box Fillet size to 2.1");
      await size.press("ArrowRight");
      await expect.poll(sizeValue).toBe("2.1");
      await expectFilletExtents(workflowFixture.build.edited);
      assert.deepEqual(errors, []);
      const edited = await page.screenshot();
      console.log("The 3D box size edit changed the evaluated fillet extents from 2 to 2.1.");
      const geometryTiming = JSON.stringify({
        stage: "geometry", meshMs, elapsedMs: Math.round(performance.now() - threeStart), ...transfer.summary(), chrome,
      });
      const geometryEvidence = await publish({
        "3d-workbench.png": workbench, "3d-edited.png": edited, "3d-geometry-timing.json": geometryTiming + "\n",
        "3d-geometry-responses.json": JSON.stringify(transfer.files(), null, 2) + "\n",
      });
      console.log(geometryEvidence, geometryTiming);
      mark("undo Box Fillet size");
      await page.locator('[id="framework.panel.history"]').click();
      await page.getByRole("button", { name: "Undo", exact: true }).click();
      await expect.poll(sizeValue).toBe("2");
      await expectFilletExtents(workflowFixture.generate.initial);
      mark("redo Box Fillet size");
      await page.getByRole("button", { name: "Redo", exact: true }).click();
      await expect.poll(sizeValue).toBe("2.1");
      await expectFilletExtents(workflowFixture.build.edited);
      assert.deepEqual(errors, []);
      console.log("The 3D size edit and evaluated fillet extents survived undo and redo.");
      mark("wait for local Box Fillet save");
      const graphValue = async () => {
        const { widgets, synapses } = await snapshot();
        return { widgets: widgets.map(({ id, kind, value }) => ({ id, kind, value })), synapses };
      };
      const retainedGraph = await graphValue();
      assert.equal(retainedGraph.widgets.find(({ id }) => id === "size")?.value, workflowFixture.build.edited[0], "The document records the inspected size.");
      const saved = page.locator('[data-semio-browser-documents="saved"]');
      await expect(saved).toBeVisible({ timeout: 120_000 });
      const retainedRoute = page.url();
      assert(!new URL(retainedRoute).searchParams.has("example"), "The editor route permits browser-local document recall.");
      const reloadStart = performance.now();
      mark("reload the saved 3D editor");
      assert.equal((await page.reload({ waitUntil: "load", timeout: 120_000 })).status(), 200);
      assert.equal(page.url(), retainedRoute);
      if (parent) await page.waitForFunction((scope) => {
        const controller = navigator.serviceWorker.controller?.scriptURL;
        return controller && new URL(controller).pathname === scope + "sw.js";
      }, mount, { timeout: 30_000 });
      await expectExample("box-fillet-preview");
      await expect.poll(graphValue, { timeout: 120_000, message: "Reload must restore the edited 3D document graph" }).toEqual(retainedGraph);
      const restoredGraphMs = Math.round(performance.now() - reloadStart);
      await expectFilletExtents(workflowFixture.build.edited);
      const restoredGeometryMs = Math.round(performance.now() - reloadStart);
      await expect(saved).toBeVisible({ timeout: 120_000 });
      assert.deepEqual(errors, []);
      const retainedEvidence = await publish({
        "3d-retained.png": await page.screenshot(),
        "3d-retained.json": JSON.stringify({ restoredGraphMs, restoredGeometryMs, extents: await filletExtents(), graph: retainedGraph }) + "\n",
      });
      console.log("The editor restored and evaluated the saved 3D document after same-tab reload.", retainedEvidence);
      if (flags.includes("--viewport-selection")) {
        mark("select the Box Fillet solid in its viewport");
        const source = await world.evaluate((host, instanceId) => {
          const instances = JSON.parse(host.getAttribute("data-instances-json"));
          const meshes = JSON.parse(host.getAttribute("data-meshes-json"));
          const instance = instances.find(({ id }) => id === instanceId);
          if (!instance || !meshes.some(({ id, role }) => id === instance.meshId && role === "solid")) return null;
          return {
            instance: instance.id, target: instance.interactionId ?? instance.id,
            revision: host.getAttribute("data-world-geometry-revision"),
            camera: host.getAttribute("data-viewport-camera-json"),
          };
        }, filletScene.instance);
        assert(source, "The viewport contains the authored Box Fillet solid.");
        const picks = () => world.evaluate((host) => ({
          visible: JSON.parse(host.getAttribute("data-selection-json")).selectedIds,
          guest: JSON.parse(host.getAttribute("data-guest-selection-json")).selectedIds,
        }));
        const unselected = async () => {
          const { visible, guest } = await picks();
          return !visible.includes(source.target) && !guest.includes(source.target);
        };
        if (!await unselected()) await world.press("Escape");
        await expect.poll(unselected, { timeout: 15_000 }).toBe(true);
        const bounds = await world.boundingBox();
        assert(bounds && bounds.width > 40 && bounds.height > 40, "The Box Fillet viewport is visible.");
        const axis = [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8];
        let point;
        const host = await world.elementHandle();
        try {
          search: for (const u of axis) for (const v of axis) {
            const coordinates = [bounds.x + bounds.width * u, bounds.y + bounds.height * v];
            await page.mouse.move(...coordinates);
            try {
              await page.waitForFunction(([element, expected]) => JSON.parse(element.getAttribute("data-selection-json")).hoverTarget?.id === expected, [host, source.target], { timeout: 250 });
              point = coordinates;
              break search;
            } catch (error) {
              if (!(error instanceof browserErrors.TimeoutError)) throw error;
            }
          }
        } finally {
          await host.dispose();
        }
        assert(point, "The real pointer did not find the authored Box Fillet solid.");
        assert.equal(await world.getAttribute("data-world-geometry-revision"), source.revision);
        assert.equal(await world.getAttribute("data-viewport-camera-json"), source.camera);
        await page.mouse.click(...point);
        const expected = { visible: [source.target], guest: [source.target] };
        await expect.poll(picks, { timeout: 20_000, message: "The viewport and native guest must both select the authored solid" }).toEqual(expected);
        assert.deepEqual(errors, []);
        const selectionEvidence = await publish({
          "3d-viewport-selection.png": await page.screenshot(),
          "3d-viewport-selection.json": JSON.stringify({ ...source, point, selected: await picks() }) + "\n",
        });
        console.log("The real viewport click selected the authored Box Fillet solid in both selection lanes.", selectionEvidence);
      }
      mark("duplicate a 3D graph node");
      // Exercise the same accessible outline and duplicate shortcut as the existing editor journey.
      const graphTab = page.getByRole("tab", { name: /^(Flow|Fluss|Workflow)/ }).first();
      if (await graphTab.count()) await graphTab.click();
      const selection = () => graph.evaluate((element) => JSON.parse(element.getAttribute("data-selection-json")).selectedIds ?? []);
      const before = await widgets();
      assert(before.length > 0 && new Set(before).size === before.length, "The 3D graph has distinct existing widget IDs.");
      const outlineNode = graph.locator("[data-graph-outline-node] > button").first();
      const selected = await outlineNode.evaluate((element) => element.closest("[data-graph-outline-node]")?.getAttribute("data-graph-outline-node"));
      assert(selected, "The accessible outline names its widget.");
      await outlineNode.focus();
      await page.keyboard.press("Enter");
      await expect.poll(selection, { timeout: 20_000 }).toEqual([selected]);
      assert(before.includes(selected), "The accessible outline selected an existing widget.");
      await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+d`);
      await expect.poll(async () => (await widgets()).length, { timeout: 60_000 }).toBe(before.length + 1);
      const after = await widgets();
      assert(before.every((id) => after.includes(id)), "Every original widget remains after duplication.");
      assert.equal(new Set(after).size, after.length, "All widget IDs remain distinct.");
      assert.equal(after.filter((id) => !before.includes(id)).length, 1, "Duplicate added exactly one new widget ID.");
      console.log("The accessible 3D graph duplicated a selected widget with a distinct ID.");
      assert.deepEqual(errors, []);
      const timing = JSON.stringify({
        meshMs, elapsedMs: Math.round(performance.now() - threeStart), ...transfer.summary(), chrome,
      });
      const evidence = await publish({
        "3d-duplicated.png": await page.screenshot(), "3d-timing.json": timing + "\n",
        "3d-responses.json": JSON.stringify(transfer.files(), null, 2) + "\n",
      });
      console.log(evidence, timing);
  } catch (error) {
    console.error(stamp());
    console.error("Runtime errors:", JSON.stringify(errors));
    console.error("Completed loopback responses:", JSON.stringify(transfer.summary()));
    const [failureImage, workspace, previewStatus] = await Promise.all([
      page.screenshot({ timeout: 5_000 }).catch(() => undefined),
      page.locator("body").innerText({ timeout: 5_000 }).then(text => text.slice(0, 5000), String),
      page.isClosed() ? [] : page.locator("[data-status-json]").evaluateAll(nodes =>
        nodes.slice(0, 8).map(node => ({ surface: node.closest("[data-surface-id]")?.getAttribute("data-surface-id"), status: node.getAttribute("data-status-json")?.slice(0, 4500) })),
      ).catch(String),
    ]);
    const partialEvidence = await publish({
      "3d-failure.json": JSON.stringify({ action, error: String(error).slice(0, 4000), timing: stamp(), runtime: errors.slice(0, 50), workspace, previewStatus, ...transfer.summary() }) + "\n",
      "3d-failure-responses.json": JSON.stringify(transfer.files(), null, 2) + "\n",
      ...(failureImage ? { "3d-failure.png": failureImage } : {}),
    }).catch(() => undefined);
    if (partialEvidence) console.error("Partial 3D evidence:", partialEvidence);
    console.error("Workspace:", workspace);
    console.error("Preview status:", JSON.stringify(previewStatus));
    throw error;
  }
} finally {
  try {
    await launch?.dispose();
  } finally {
    await origin.close();
  }
}
