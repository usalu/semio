import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, expect } from "@playwright/test";
import { verifyDemoSvgV1 } from "./verify-demo-svg.mjs";

import { probeRectangleEdgesV1 } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/🔬️canvas/🟦️.ts";
import drawingFixture from "../../../../../../../✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };
import workflowFixture from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🎬️workflows/🔣️.json" with { type: "json" };

assert(process.argv[2], "Pass the checked Procedural site directory.");
const root = resolve(process.argv[2]);
const mime = new Map([
  [".html", "text/html; charset=utf-8"],
  [".js", "text/javascript; charset=utf-8"],
  [".mjs", "text/javascript; charset=utf-8"],
  [".css", "text/css; charset=utf-8"],
  [".json", "application/json; charset=utf-8"],
  [".wasm", "application/wasm"],
  [".svg", "image/svg+xml"],
  [".png", "image/png"],
  [".woff2", "font/woff2"],
]);

const server = createServer(async (request, response) => {
  try {
    const url = new URL(request.url, "http://localhost");
    const path = resolve(root, "." + decodeURIComponent(url.pathname === "/" ? "/index.html" : url.pathname));
    const file = path.startsWith(root + sep) && await stat(path).catch(() => undefined);
    const found = file && file.isFile();
    const served = found ? path : resolve(root, "404.html");
    response.writeHead(found ? 200 : 404, {
      "Content-Type": mime.get(extname(served)) ?? "application/octet-stream",
      "Content-Length": found ? file.size : (await stat(served)).size,
    });
    if (request.method === "HEAD") response.end();
    else createReadStream(served).pipe(response);
  } catch {
    response.writeHead(500).end();
  }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const url = `http://127.0.0.1:${server.address().port}`;
let browser;
try {
  browser = await chromium.launch({
    downloadsPath: resolve(import.meta.dirname, "🗑️generated", "downloads"),
    args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"],
  });
  const context = await browser.newContext({ locale: "en-US" });
  const page = await context.newPage();
  const errors = [];
  const observe = (target) => {
    target.on("pageerror", (error) => errors.push(error.message));
    target.on("console", (message) => { if (message.type() === "error") errors.push(message.text()); });
    target.on("response", (response) => {
      if (response.status() >= 400 && response.url().startsWith(url) && !response.url().endsWith("/missing")) {
        errors.push(`${response.status()} ${decodeURI(response.url())}`);
      }
    });
  };
  observe(page);

  assert.equal((await page.goto(url + "/missing")).status(), 404);
  const started = Date.now();
  assert.equal((await page.goto(url)).status(), 200);
  const open2d = page.getByRole("link", { name: "Open Procedural 2D" });
  const open3d = page.getByRole("link", { name: "Open Procedural 3D" });
  await open2d.waitFor({ timeout: 10_000 });
  await open3d.waitFor({ timeout: 10_000 });
  console.log(`Site navigation ready in ${Date.now() - started} ms`);
  const mobile = await browser.newContext({ locale: "de-DE", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const mobilePage = await mobile.newPage();
  observe(mobilePage);
  assert.equal((await mobilePage.goto(url)).status(), 200);
  await mobilePage.getByRole("link", { name: "Prozedural 2D öffnen" }).waitFor({ timeout: 10_000 });
  await mobilePage.getByRole("link", { name: "Prozedural 3D öffnen" }).waitFor({ timeout: 10_000 });
  assert(await mobilePage.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
  await mobile.close();
  if (process.env.PROCEDURAL_SMOKE_LANDING_ONLY === "1") {
    assert.deepEqual(errors, []);
  } else {
    try {
      const manifest = JSON.parse(await readFile(resolve(root, "🔣️site.json"), "utf8"));
      assert.equal(manifest.keepsDocuments, true, "The release must retain browser documents.");
      const twoStart = Date.now();
      await open2d.click();
      const examplePicker = page.locator('[id="playground.navbar.fixture"]');
      const selectExample = async (name) => {
        await examplePicker.click({ timeout: 60_000 });
        await page.getByRole("option", { name }).click();
      };
      await selectExample(/^No Example$/i);
      await selectExample(/^Demo$/i);
      const width = page.getByRole("slider", { name: "Width", exact: true }).first();
      await width.waitFor({ timeout: 60_000 });
      const value = () => width.evaluate((node) => node.getAttribute("aria-valuenow") ?? node.value);
      assert.equal(String(await value()), "30");
      const expectWidth = (expectedWidth) => expect.poll(async () => String(await value())).toBe(String(expectedWidth));
      const canvasPage = { probe: (expression) => page.evaluate(expression) };
      const editorSurfaces = ["generation2d.play.preview", "window:generation2d-preview"];
      const expectPaintedWidth = (expectedWidth) => expect.poll(async () => {
        for (const surface of editorSurfaces) {
          const edges = await probeRectangleEdgesV1(canvasPage, surface, expectedWidth, drawingFixture.height);
          if (edges?.length === 4 && edges.every((contrast) => contrast >= 4)) return true;
        }
        return false;
      }, { timeout: 30_000 }).toBe(true);
      await expectPaintedWidth(30);
      await width.press("ArrowRight");
      await expectWidth(31);
      await expectPaintedWidth(31);
      const history = page.locator('[id="framework.panel.history"]');
      await history.press("ControlOrMeta+z");
      await expectWidth(30);
      await expectPaintedWidth(30);
      await history.press("ControlOrMeta+Shift+Z");
      await expectWidth(31);
      await expectPaintedWidth(31);
      console.log(`2D editor mounted, edited, undid and redid the painted Demo in ${Date.now() - twoStart} ms`);
      const exportDrawing = async (expectedWidth) => {
        await history.press("ControlOrMeta+Shift+E");
        await page.getByRole("treeitem", { name: /^Export Drawing.*…?$/i }).waitFor();
        await page.getByRole("combobox", { name: /^Format$/i }).click();
        await page.getByRole("option", { name: /^SVG Drawing$/i }).click();
        const [drawing] = await Promise.all([
          page.waitForEvent("download", { timeout: 30_000 }),
          page.getByRole("button", { name: /^Execute$/i }).press("Enter"),
        ]);
        await verifyDemoSvgV1({ filename: drawing.suggestedFilename(), content: await readFile(await drawing.path()) }, AbortSignal.timeout(1000), expectedWidth);
      };
      await exportDrawing(31);
      const previewTab = page.locator('[data-slot="mode-dock-tab"]').filter({ has: page.getByRole("tab", { name: "Preview", exact: true }) });
      await expect(previewTab).toHaveCount(1);
      await previewTab.locator('[data-slot="mode-dock-tab-close"]').click();
      await expect(previewTab).toHaveCount(0);
      for (const surface of editorSurfaces) {
        await expect(page.locator(`[data-surface-id="${surface}"] canvas`)).toHaveCount(0);
      }
      await width.press("ArrowRight");
      await expectWidth(32);
      await exportDrawing(32);
      await expect(previewTab).toHaveCount(0);
      console.log("Both SVGs contain the correct edits, including the edit made after closing the preview.");
      await page.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 30_000 });
      await page.getByRole("link", { name: "All editors" }).click();
      const threeStart = Date.now();
      await open3d.click();
      await selectExample(/^Mesh Workbench$/i);
      await page.locator('[id="framework.panel.artifact"]').click();
      await expect(page.getByRole("treeitem", { name: /\bEvaluated\b/ })).toHaveCount(7, { timeout: 30_000 });
      await expect(page.getByRole("treeitem", { name: /\b(?:Queued|Computing|Blocked|Error)\b/i })).toHaveCount(0);
      const preview = page.getByRole("application", { name: "3D preview canvas" });
      await preview.waitFor({ timeout: 30_000 });
      assert((await preview.boundingBox())?.width > 0, "The 3D preview has a visible viewport.");
      const sceneHost = page.locator(".semio-world-3d-host[data-meshes-json][data-instances-json]:visible");
      await expect.poll(() => sceneHost.evaluateAll((hosts) => hosts.some((host) => {
        const meshes = JSON.parse(host.getAttribute("data-meshes-json"));
        const instances = JSON.parse(host.getAttribute("data-instances-json"));
        return meshes.some((mesh) =>
          mesh.role === "solid" && mesh.data?.positions?.length >= 9 &&
          mesh.data?.indices?.length >= 3 && instances.some((instance) => instance.meshId === mesh.id));
      })), { timeout: 30_000 }).toBe(true);
      assert.deepEqual(errors, []);
      console.log(`3D editor evaluated the Mesh Workbench and displayed its visible preview in ${Date.now() - threeStart} ms`);
      await selectExample(/^Box Fillet Preview$/i);
      const sizeRow = page.getByRole("treeitem").and(page.locator('[data-ui-node-key="n:size"]'));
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
        await expect.poll(async () => (await filletExtents()).some((extents) => extents && sorted.every((value, axis) => Math.abs(value - extents[axis]) <= workflowFixture.tolerance)), { timeout: 30_000 }).toBe(true);
      };
      await expectFilletExtents(workflowFixture.generate.initial);
      await sizeRow.click({ timeout: 30_000 });
      await page.locator('[id="framework.panel.inspection"]').click();
      const size = page.getByRole("slider", { name: "Value", exact: true });
      const sizeValue = () => size.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
      await expect.poll(sizeValue).toBe("2");
      await size.press("ArrowRight");
      await expect.poll(sizeValue).toBe("2.1");
      await expectFilletExtents(workflowFixture.build.edited);
      assert.deepEqual(errors, []);
      console.log("The 3D box size edit changed the evaluated fillet extents from 2 to 2.1.");
      await context.setOffline(true);
      try {
        const restored = await context.newPage();
        observe(restored);
        assert.equal((await restored.goto(url + "/#/generation2d")).status(), 200);
        await restored.locator('[id="playground.navbar.fixture"]').waitFor({ timeout: 60_000 });
        const restoredWidth = restored.getByRole("slider", { name: "Width", exact: true }).first();
        await expect.poll(() => restoredWidth.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value), undefined, { timeout: 1500 }).catch(() => null), { timeout: 30_000 }).toBe("32");
        await restored.getByRole("link", { name: "All editors" }).click();
        await restored.getByRole("link", { name: "Open Procedural 3D" }).click();
        const offlinePicker = restored.locator('[id="playground.navbar.fixture"]');
        await offlinePicker.click({ timeout: 60_000 });
        await restored.getByRole("option", { name: /^Mesh Workbench$/i }).click();
        await restored.locator('[id="framework.panel.artifact"]').click();
        await expect(restored.getByRole("treeitem", { name: /\bEvaluated\b/ })).toHaveCount(7, { timeout: 30_000 });
        await expect(restored.getByRole("treeitem", { name: /\b(?:Queued|Computing|Blocked|Error)\b/i })).toHaveCount(0);
        await restored.getByRole("application", { name: "3D preview canvas" }).waitFor({ timeout: 30_000 });
        const offlineScene = restored.locator(".semio-world-3d-host[data-meshes-json][data-instances-json]:visible");
        await expect.poll(() => offlineScene.evaluateAll((hosts) => hosts.some((host) => {
          const meshes = JSON.parse(host.getAttribute("data-meshes-json"));
          const instances = JSON.parse(host.getAttribute("data-instances-json"));
          return meshes.some((mesh) => mesh.role === "solid" && mesh.data?.positions?.length >= 9 && mesh.data?.indices?.length >= 3 && instances.some((instance) => instance.meshId === mesh.id));
        })), { timeout: 30_000 }).toBe(true);
        await restored.close();
        assert.deepEqual(errors, []);
        console.log("Offline: reopened the edited 2D document at width 32 and evaluated the 3D Mesh Workbench with a visible solid mesh.");
      } finally {
        await context.setOffline(false);
      }
      const wiringContext = await browser.newContext({ locale: "en-US" });
      try {
        const wiring = await wiringContext.newPage();
        observe(wiring);
        assert.equal((await wiring.goto(url)).status(), 200);
        await wiring.getByRole("link", { name: "Open Procedural 2D" }).click();
        const picker = wiring.locator('[id="playground.navbar.fixture"]');
        await picker.click({ timeout: 60_000 });
        await wiring.getByRole("option", { name: /^No Example$/i }).click();
        await wiring.locator('[id="framework.panel.catalogue"]').click();
        const row = (key) => wiring.getByRole("treeitem").and(wiring.locator(`[data-ui-node-key="${key}"]`));
        await row("procedural2d-play-catalogue.inputs").press("ArrowRight");
        await row("procedural2d-play-catalogue.inputSlider").getByRole("button", { name: "Slider", exact: true }).click();
        await row("procedural2d-play-catalogue.draw/Shapes").press("ArrowRight");
        await row("procedural2d-play-catalogue.neuron.draw.shape.rect").getByRole("button", { name: "Rect", exact: true }).click();
        await wiring.getByRole("button", { name: "Connect ports", exact: true }).click();
        await wiring.getByTestId("flow-connect-source-node").press("s");
        await wiring.getByTestId("flow-connect-source-port").press("n");
        await wiring.getByTestId("flow-connect-target-node").press("r");
        await wiring.getByTestId("flow-connect-target-port").press("w");
        await wiring.getByTestId("flow-connect-submit").click();
        const graph = wiring.locator('[data-surface-id="generation2d.play.main"][data-host-snapshot-json]');
        const graphMatches = () => graph.evaluateAll((hosts) => hosts.some((host) => {
          const snapshot = JSON.parse(host.getAttribute("data-host-snapshot-json"));
          return JSON.stringify(snapshot.widgets.map((widget) => widget.id)) === JSON.stringify(["slider_2", "draw_shape_rect_2"]) &&
            JSON.stringify(snapshot.synapses.map((wire) => `${wire.from}>${wire.to}.${wire.toPort}`)) === JSON.stringify(["slider_2>draw_shape_rect_2.width"]);
        }));
        await expect.poll(graphMatches, { timeout: 30_000 }).toBe(true);
        const slider = wiring.getByRole("slider").first();
        await slider.press("End");
        const sliderValue = () => slider.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
        await expect.poll(sliderValue).toBe("10");
        const canvasPage = { probe: (expression) => wiring.evaluate(expression) };
        const expectRectangle = async (surface) => {
          await expect.poll(async () => {
            const edges = await probeRectangleEdgesV1(canvasPage, surface, 10, 10);
            const narrow = await probeRectangleEdgesV1(canvasPage, surface, 3, 10);
            return edges?.length === 4 && edges.every((contrast) => contrast >= 4) && narrow?.[3] < 4;
          }, { timeout: 30_000 }).toBe(true);
        };
        await expectRectangle("generation2d.play.preview");
        await wiring.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 30_000 });
        await wiring.reload();
        await expect.poll(graphMatches, { timeout: 60_000 }).toBe(true);
        await expect.poll(sliderValue, { timeout: 30_000 }).toBe("10");
        await wiring.locator('[id="playground.navbar.roles.viewer"]').click();
        await expectRectangle("generation2d.view.preview");
        assert.deepEqual(errors, []);
        console.log("A newly wired 2D graph survived reload and its viewer painted the evaluated 10 × 10 rectangle.");
      } finally {
        await wiringContext.close();
      }
    } catch (error) {
      console.error("Page messages", JSON.stringify(errors));
      console.error((await page.locator("body").innerText()).slice(0, 4000));
      throw error;
    }
  }
} finally {
  await browser?.close();
  await new Promise((done) => server.close(done));
}
