import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, expect } from "@playwright/test";
import { PNG } from "pngjs";
import { publishBrowserProof } from "./browser-proof.mjs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🍄️hexagonal-mushroom-column/🧪️tests/🧫️fixtures/🧩️example/🔣️.json" with { type: "json" };
import paintFixture from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🧊️generation3d/🔣️.json" with { type: "json" };

assert(process.argv[2], "Pass the checked site-c-final7 directory.");
const root = resolve(process.argv[2]);
const manifest = JSON.parse(await readFile(resolve(root, "🔣️site.json"), "utf8"));
assert.equal(manifest.build, "26ba33b3e6430aac", "This diagnostic is scoped to the named historical build.");
assert.equal(fixture.example, "hexagonal-mushroom-column");
assert.equal(fixture.preview.node, "extrude");
const initial = fixture.delivery.boundingBoxMax;
const minimum = fixture.delivery.boundingBoxMin;
const tolerance = fixture.delivery.boundingBoxTolerance;
const edited = [initial[0], initial[1], initial[2] + 0.5];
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
  } catch { response.writeHead(500).end(); }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const url = `http://127.0.0.1:${server.address().port}`;
let browser;
try {
  browser = await chromium.launch({ args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, colorScheme: "dark" });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => { if (message.type() === "error") errors.push(message.text()); });
  page.on("response", (response) => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
  page.on("requestfailed", (request) => errors.push(`${request.url()} ${request.failure()?.errorText}`));
  assert.equal((await page.goto(url + "/#/generation3d")).status(), 200);
  const slider = page.getByRole("slider", { name: /Column Height/i });
  await expect(slider).toHaveCount(1, { timeout: 120_000 });
  const sliderValue = () => slider.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
  await expect.poll(sliderValue, { timeout: 120_000 }).toBe("6");
  const scene = page.locator(".semio-world-3d-host[data-meshes-json][data-instances-json]:visible");
  const bounds = () => scene.evaluateAll((hosts) => hosts.flatMap((host) => {
    const meshes = JSON.parse(host.getAttribute("data-meshes-json"));
    const instances = JSON.parse(host.getAttribute("data-instances-json"));
    return instances.filter((instance) => instance.id.startsWith("extrude@")).flatMap((instance) => {
      const mesh = meshes.find((candidate) => candidate.id === instance.meshId && candidate.role === "solid");
      const positions = mesh?.data?.positions, indices = mesh?.data?.indices;
      if (!Array.isArray(positions) || positions.length < 9 || positions.length % 3 || !Array.isArray(indices) || indices.length < 60 || indices.length % 3 || positions.some((value) => !Number.isFinite(value)) || indices.some((value) => !Number.isInteger(value) || value < 0 || value >= positions.length / 3)) return [];
      const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
      positions.forEach((value, index) => {
        const axis = index % 3, placed = value * (instance.scale?.[axis] ?? 1) + (instance.position?.[axis] ?? 0);
        min[axis] = Math.min(min[axis], placed);
        max[axis] = Math.max(max[axis], placed);
      });
      return [{ min, max, triangles: indices.length / 3 }];
    });
  }));
  const expectBounds = async (maximum) => expect.poll(async () => (await bounds()).some((box) => minimum.every((value, axis) => Math.abs(box.min[axis] - value) <= tolerance) && maximum.every((value, axis) => Math.abs(box.max[axis] - value) <= tolerance)), { timeout: 120_000 }).toBe(true);
  await expectBounds(initial);
  const canvas = scene.locator("canvas").first();
  await expect(canvas).toBeVisible();
  const before = await canvas.screenshot();
  await slider.press("ArrowRight");
  await expect.poll(sliderValue, { timeout: 60_000 }).toBe("6.5");
  await expectBounds(edited);
  const after = await canvas.screenshot();
  const a = PNG.sync.read(before), b = PNG.sync.read(after);
  assert.deepEqual([b.width, b.height], [a.width, a.height]);
  const inset = Math.max(1, Math.floor(Math.min(a.width, a.height) / 4));
  let changed = 0;
  const beforeColors = new Set(), afterColors = new Set();
  for (let y = inset; y < a.height - inset; y++) for (let x = inset; x < a.width - inset; x++) {
    const i = (y * a.width + x) * 4;
    if (a.data[i] !== b.data[i] || a.data[i + 1] !== b.data[i + 1] || a.data[i + 2] !== b.data[i + 2]) changed++;
    if ((x - inset) % 2 === 0 && (y - inset) % 2 === 0) {
      beforeColors.add((a.data[i] << 16) | (a.data[i + 1] << 8) | a.data[i + 2]);
      afterColors.add((b.data[i] << 16) | (b.data[i + 1] << 8) | b.data[i + 2]);
    }
  }
  assert(beforeColors.size >= paintFixture.gpu.minimumInteriorColors && afterColors.size >= paintFixture.gpu.minimumInteriorColors, "Both 3D canvas interiors must contain visible variation.");
  assert(changed >= paintFixture.gpu.minimumChangedInteriorPixels, "The 3D canvas interior must change after the edit.");
  assert.deepEqual(errors, []);
  const evidence = await publishBrowserProof(root, {
    "3d-column-before.png": before,
    "3d-column-after.png": after,
    "3d-column-diagnostic.json": JSON.stringify({ build: manifest.build, example: fixture.example, slider: [6, 6.5], minimum, initialMaximum: initial, editedMaximum: edited, tolerance, changedInteriorPixels: changed }, null, 2) + "\n",
  });
  console.log("Historical 3D column diagnostic:", evidence);
  await context.close();
} finally {
  await browser?.close();
  await new Promise((done) => server.close(done));
}
