import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, expect } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";
import workflowFixture from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/🎬️workflows/🔣️.json" with { type: "json" };

assert(process.argv[2], "Pass the checked Procedural site directory.");
const root = resolve(process.argv[2]);
const variant = process.argv[3] ?? "2d";
assert(["2d", "3d"].includes(variant), "Choose 2d or 3d.");
const mime = new Map([[".html", "text/html; charset=utf-8"], [".js", "text/javascript; charset=utf-8"], [".mjs", "text/javascript; charset=utf-8"], [".css", "text/css; charset=utf-8"], [".json", "application/json; charset=utf-8"], [".wasm", "application/wasm"], [".svg", "image/svg+xml"], [".png", "image/png"], [".woff2", "font/woff2"]]);
const server = createServer(async (request, response) => {
  try {
    const url = new URL(request.url, "http://localhost");
    const path = resolve(root, "." + decodeURIComponent(url.pathname === "/" ? "/index.html" : url.pathname));
    const file = path.startsWith(root + sep) && await stat(path).catch(() => undefined);
    const found = file && file.isFile();
    const served = found ? path : resolve(root, "404.html");
    response.writeHead(found ? 200 : 404, { "Content-Type": mime.get(extname(served)) ?? "application/octet-stream", "Content-Length": found ? file.size : (await stat(served)).size });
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
  browser = await chromium.launch({ args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
  const errors = [];
  const observe = (page) => {
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("console", (message) => { if (message.type() === "error") errors.push(message.text()); });
    page.on("response", (response) => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
    page.on("requestfailed", (request) => errors.push(`${request.url()} ${request.failure()?.errorText}`));
  };
  const openDemo = async (context) => {
    const page = await context.newPage();
    observe(page);
    assert.equal((await page.goto(url)).status(), 200);
    await page.getByRole("link", { name: "Open Procedural 2D" }).click();
    const picker = page.locator('[id="playground.navbar.fixture"]');
    for (const name of [/^No Example$/i, /^Demo$/i]) {
      await picker.click({ timeout: 60_000 });
      await page.getByRole("option", { name }).click();
    }
    const graph = page.locator('[data-surface-id="generation2d.play.main"][data-host-snapshot-json]:visible');
    await expect(graph).toHaveCount(1, { timeout: 60_000 });
    const width = page.getByRole("slider", { name: "Width", exact: true }).first();
    await expect.poll(() => widthValue(width), { timeout: 60_000 }).toBe("30");
    return { page, graph, width };
  };
  const graphValue = (graph) => graph.evaluate((element) => {
    const value = JSON.parse(element.getAttribute("data-host-snapshot-json"));
    return { widgets: value.widgets.map(({ id, kind, value }) => ({ id, kind, value })), synapses: value.synapses };
  });
  const widthValue = (width) => width.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
  const selectFilletSize = async (page) => {
    const row = page.locator('[data-ui-node-key="n:size"]:visible');
    if (!await row.isVisible()) await page.locator('[id="framework.panel.artifact"]').click();
    await row.click({ timeout: 120_000 });
    await page.locator('[id="framework.panel.inspection"]').click();
    return page.getByRole("slider", { name: "Value", exact: true });
  };
  const openFillet = async (context) => {
    const page = await context.newPage();
    observe(page);
    assert.equal((await page.goto(url)).status(), 200);
    await page.getByRole("link", { name: "Open Procedural 3D" }).click();
    await page.locator('[id="playground.navbar.fixture"]').click({ timeout: 60_000 });
    await page.getByRole("option", { name: /^Box Fillet Preview$/i }).click();
    const graph = page.getByRole("application").and(page.locator("[data-host-snapshot-json]:visible"));
    const fixture = workflowFixture.examples.find((example) => example.id === "box-fillet-preview");
    assert(fixture, "The workflow fixture declares Box Fillet Preview.");
    await expect(graph).toHaveCount(1, { timeout: 60_000 });
    await expect.poll(async () => (await graphValue(graph)).widgets.map((widget) => widget.id).sort(), { timeout: 120_000 }).toEqual([...fixture.widgets].sort());
    const size = await selectFilletSize(page);
    await expect.poll(() => widthValue(size), { timeout: 60_000 }).toBe("2");
    return { page, graph, size };
  };
  const expectFilletExtents = async (page, expected) => {
    const sceneHost = page.locator(".semio-world-3d-host[data-meshes-json][data-instances-json]:visible");
    const sorted = [...expected].sort((a, b) => a - b);
    await expect.poll(async () => {
      const scenes = await sceneHost.evaluateAll((hosts) => hosts.map((host) => ({ meshes: JSON.parse(host.getAttribute("data-meshes-json")), instances: JSON.parse(host.getAttribute("data-instances-json")) })));
      const coordinates = (value, key = "") => Array.isArray(value)
        ? /position|edge|line|point/iu.test(key) && value.length >= 6 && value.length % 3 === 0 && value.every((item) => typeof item === "number" && Number.isFinite(item))
          ? [value] : value.flatMap((item) => coordinates(item, key))
        : value !== null && typeof value === "object" ? Object.entries(value).flatMap(([name, item]) => coordinates(item, name)) : [];
      return scenes.some((scene) => {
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
        const extents = max.map((value, axis) => value - min[axis]).sort((a, b) => a - b);
        return min.every(Number.isFinite) && sorted.every((value, axis) => Math.abs(value - extents[axis]) <= workflowFixture.tolerance);
      });
    }, { timeout: 120_000 }).toBe(true);
  };
  const palette = async (page, graph, title, command) => {
    await page.keyboard.press("Escape");
    await graph.focus();
    await page.keyboard.press("ControlOrMeta+p");
    await page.locator("[role=dialog] [data-slot=command-input]").first().fill(title);
    await expect(page.locator(`[data-command-item-id$="${command}"]`).first()).toBeVisible();
    const active = page.locator("[role=option][aria-selected=true]").first();
    for (let step = 0; step < 12 && !(await active.getAttribute("data-command-item-id"))?.endsWith(command); step++) await page.keyboard.press("ArrowDown");
    assert((await active.getAttribute("data-command-item-id"))?.endsWith(command));
    await page.keyboard.press("Enter");
  };
  const source = await browser.newContext({ locale: "en-US", acceptDownloads: true });
  let bytes, filename, expected;
  try {
    const opened = variant === "3d" ? await openFillet(source) : await openDemo(source);
    const { page, graph } = opened;
    const control = variant === "3d" ? opened.size : opened.width;
    if (variant === "3d") await expectFilletExtents(page, workflowFixture.generate.initial);
    await control.press("ArrowRight");
    await expect.poll(() => widthValue(control)).toBe(variant === "3d" ? "2.1" : "31");
    await expect.poll(async () => (await graphValue(graph)).widgets.find((widget) => widget.id === (variant === "3d" ? "size" : "slider"))?.value).toBe(variant === "3d" ? 2.1 : 31);
    if (variant === "3d") await expectFilletExtents(page, workflowFixture.build.edited);
    expected = await graphValue(graph);
    if (variant === "2d") assert(expected.synapses.some((wire) => wire.from === "slider" && wire.to === "rect" && wire.toPort === "width"));
    else assert(expected.synapses.some((wire) => wire.from === "size" && wire.to === "box"));
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 60_000 }), palette(page, graph, "Export Document", "exportArtifactDocument")]);
    filename = download.suggestedFilename();
    assert(filename.endsWith(".semio-archive"));
    bytes = await readFile(await download.path());
    assert(bytes.length > 0);
  } finally {
    await source.close();
  }
  const destination = await browser.newContext({ locale: "en-US" });
  try {
    const opened = variant === "3d" ? await openFillet(destination) : await openDemo(destination);
    const { page, graph } = opened;
    if (variant === "3d") await expectFilletExtents(page, workflowFixture.generate.initial);
    else {
      await opened.width.press("ArrowRight");
      await opened.width.press("ArrowRight");
      await expect.poll(() => widthValue(opened.width)).toBe("32");
    }
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60_000 }), palette(page, graph, "Import Document", "importArtifactDocument")]);
    await chooser.setFiles({ name: filename, mimeType: "application/octet-stream", buffer: bytes });
    await expect(page.getByText(`Opened “${filename}” as a new document.`, { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect.poll(() => graphValue(graph), { timeout: 120_000 }).toEqual(expected);
    const importedControl = variant === "3d" ? await selectFilletSize(page) : opened.width;
    await expect.poll(() => widthValue(importedControl), { timeout: 60_000 }).toBe(variant === "3d" ? "2.1" : "31");
    if (variant === "3d") await expectFilletExtents(page, workflowFixture.build.edited);
    assert.deepEqual(errors, []);
    if (variant === "3d") {
      const evidence = await publishBrowserProof(root, { "document-roundtrip-3d.json": JSON.stringify({ variant, filename, archiveBytes: bytes.length, size: 2.1, extents: workflowFixture.build.edited, widgets: expected.widgets, synapses: expected.synapses }, null, 2) + "\n" });
      console.log("3D archive round-trip evidence:", evidence);
    }
    console.log(`A downloaded editable ${variant.toUpperCase()} document reopened in a fresh browser context with its edited slider and graph.`);
  } finally {
    await destination.close();
  }
} finally {
  await browser?.close();
  await new Promise((done) => server.close(done));
}
