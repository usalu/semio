import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream, existsSync } from "node:fs";
import { mkdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { NodeIO } from "@gltf-transform/core";
import { KHRMaterialsClearcoat, KHRMaterialsEmissiveStrength } from "@gltf-transform/extensions";
import { zipSync } from "fflate";
import { validateBytes } from "gltf-validator";
import { chromium, type Browser, type Locator, type Page } from "playwright";
import deepLink from "./pages-deep-link.json" with { type: "json" };
import { fixtureGlb } from "./glb-fixture.mjs";

const distributionModule = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution");
const siteModule = resolve(distributionModule, "🌐️static-site");
const { closeStaticSite, serveStaticSite } = await import(resolve(siteModule, "🗄️host/🟦️.ts"));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const verified = resolve(generated, "verified-release.sha256");
const gltf = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any");
const naturalFixtures = resolve(gltf, "✏️editor/🧪️tests/🧫️fixtures/📂️natural");
const demoAssets = resolve(gltf, "📚️examples/🎬️demo/🖼️assets");
const demoInput = await Bun.file(resolve(demoAssets, "🧊️demo.expected.json")).json() as {
  nodes: number;
  meshes: number;
  primitives: number;
  materials: number;
  textures: number;
  animations: { name: string; channels: number }[];
  extensionsUsed: string[];
};

async function archiveInput() {
  const triangle = await Bun.file(resolve(naturalFixtures, "triangle.gltf")).json();
  const positions = Buffer.from(triangle.buffers[0].uri.split(",")[1], "base64");
  const colors = Buffer.from([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255]);
  const textureCoordinates = Buffer.alloc(24);
  [0, 0, 1, 0, 0, 1].forEach((value, index) => textureCoordinates.writeFloatLE(value, index * 4));
  const vertexAttributes = Buffer.concat([colors, textureCoordinates]);
  const buffer = triangle.buffers.push({ uri: "resources/colors.bin", byteLength: vertexAttributes.length }) - 1;
  const bufferView = triangle.bufferViews.push({ buffer, byteLength: colors.length }) - 1;
  const accessor = triangle.accessors.push({ bufferView, componentType: 5121, normalized: true, count: 3, type: "VEC4" }) - 1;
  const uvView = triangle.bufferViews.push({ buffer, byteOffset: colors.length, byteLength: textureCoordinates.length }) - 1;
  const uvAccessor = triangle.accessors.push({ bufferView: uvView, componentType: 5126, count: 3, type: "VEC2" }) - 1;
  const primitive = triangle.meshes[0].primitives[0];
  primitive.attributes.COLOR_0 = accessor;
  primitive.attributes.TEXCOORD_0 = uvAccessor;
  primitive.material = 0;
  triangle.images = [{ name: "Header sample", uri: "resources/header.jpg" }];
  triangle.textures = [{ source: 0 }];
  triangle.materials = [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 } } }];
  const { cases } = await Bun.file(resolve(gltf, "🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/jpeg-dimensions.json")).json();
  const textureFixture = cases.find((item: { name: string }) => item.name === "fill-before-frame");
  assert.ok(textureFixture);
  const texture = Buffer.from(textureFixture.base64, "base64");
  const textureDimensions: [number, number] = textureFixture.expected;
  triangle.buffers[0].uri = "resources/positions.bin?revision=1#data";
  Object.assign(triangle.accessors[0], { min: [0, 0, 0], max: [1, 1, 0] });
  const manifest = new TextEncoder().encode(JSON.stringify(triangle));
  const archive = Buffer.from(zipSync({
    "model/triangle.gltf": manifest,
    "model/resources/positions.bin": positions,
    "model/resources/colors.bin": vertexAttributes,
    "model/resources/header.jpg": texture,
  }));
  return { manifest, positions, colors, vertexAttributes, texture, textureDimensions, archive };
}

async function truncatedGlb() {
  const { cases } = await Bun.file(resolve(gltf, "🚪️io/📥️import/🧪️tests/glb-buffer.json")).json();
  const test = cases.find((item: { name: string }) => item.name === "short-bin");
  assert.ok(test);
  return fixtureGlb(test.document, test.bin);
}

const digestOf = async (path: string) => {
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(path)) digest.update(chunk);
  return digest.digest("hex");
};

async function verifyPublication(folder: string, shellOnly: boolean) {
  const host: string = (await Bun.file(resolve(distributionModule, "🪪️site/🔣️.json")).json())["stdio-gltf"].host;
  const receiptPath = resolve(folder, ".semio-site.json");
  const receiptSha256 = await digestOf(receiptPath);
  const receipt: { files: { path: string; bytes: number; sha256: string }[] } = await Bun.file(receiptPath).json();
  const listed = new Set(receipt.files.map(file => file.path));
  assert.equal(listed.size, receipt.files.length);
  for (const path of ["index.html", "404.html", "LICENSES.txt", "semio-release.json", "semio-offline.js", "social.png", "manifest.webmanifest", "icon-192.png", "icon-512.png", ".nojekyll"]) assert.ok(listed.has(path), path);
  const { staticSiteFindings } = await import(resolve(siteModule, "🟦️.ts"));
  for (const file of receipt.files) {
    const path = resolve(folder, file.path);
    const withinFolder = relative(folder, path).replaceAll("\\", "/");
    assert.equal(withinFolder, file.path);
    assert.ok(!withinFolder.split("/").includes(".."));
    assert.equal((await stat(path)).size, file.bytes, file.path);
    assert.ok(file.bytes < 100_000_000, file.path);
    assert.equal(await digestOf(path), file.sha256, file.path);
    if (!file.path.endsWith(".gz.bin")) assert.deepEqual(staticSiteFindings(await readFile(path), [userInfo().username]), [], file.path);
  }
  const licences = await readFile(resolve(folder, "LICENSES.txt"), "utf8");
  for (const row of [/^==== semio ====$/mu, /^==== three \d/mu, /^==== serde \d/mu, /^==== Font /mu]) assert.match(licences, row);
  const checkout = existsSync(resolve(folder, ".git"));
  if (checkout) {
    assert.equal((await readFile(resolve(folder, "CNAME"), "utf8")).trim(), host);
    assert.ok((await stat(resolve(folder, "README.md"))).size > 0);
  }
  if (!shellOnly) {
    if (checkout) assert.equal(receiptSha256, (await readFile(verified, "utf8")).trim(), "The checkout holds another release than the verified candidate");
    const site = (await Bun.file(resolve(siteModule, "🎛️sites/🔣️.json")).json()).gltf;
    const { verifyStaticSiteInputs } = await import(resolve(siteModule, "🎛️sites/🟦️.ts"));
    await verifyStaticSiteInputs(folder, site.requiredFiles, undefined, site.requiredApps);
  }
  return { checkout, receiptSha256 };
}

function observePage(page: Page, origin: string, route404?: URL) {
  const errors: string[] = [];
  const failedRequests: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("requestfailed", request => {
    const error = request.failure()?.errorText;
    const url = new URL(request.url());
    if (url.origin === origin && error !== "net::ERR_ABORTED") {
      failedRequests.push(`${error} ${url.pathname}`);
    }
  });
  page.on("response", response => {
    const url = new URL(response.url());
    const routeFallback = route404 && response.status() === 404 && response.request().isNavigationRequest()
      && url.pathname === route404.pathname && url.search === route404.search;
    if (url.origin === origin && response.status() >= 400 && !routeFallback) {
      failedRequests.push(`${response.status()} ${url.pathname}`);
    }
  });
  return { errors, failedRequests };
}

const applicationSelector = (shellOnly: boolean) => shellOnly ? "#root > *" : "[data-semio-os-ready]";

const waitForApplication = async (page: Page, shellOnly: boolean) => {
  await page.locator(applicationSelector(shellOnly)).first().waitFor({ state: "attached", timeout: 180_000 });
  if (shellOnly) return;
  await page.locator(".semio-world-3d-host canvas").first().waitFor({ state: "visible", timeout: 60_000 });
};

async function dismissPreviewNotice(page: Page) {
  const close = page.locator("[data-semio-preview] button[aria-label]");
  if (await close.isVisible()) await close.click();
}

async function verifyDeepLink(browser: Browser, origin: string, shellOnly: boolean) {
  const route = new URL(deepLink.path + deepLink.query + deepLink.fragment, origin);
  const context = await browser.newContext({ locale: deepLink.locale });
  try {
    const page = await context.newPage();
    const { errors, failedRequests } = observePage(page, origin, route);
    const start = performance.now();
    const response = await page.goto(route.href, { waitUntil: "domcontentloaded" });
    assert.equal(response?.status(), 404);
    await waitForApplication(page, shellOnly);
    if (!shellOnly) await page.getByRole("button", { name: deepLink.openFiles, exact: true }).waitFor({ timeout: 20_000 });
    assert.equal(page.url(), route.href);
    assert.deepEqual(errors, []);
    assert.deepEqual(failedRequests, []);
    return Math.round(performance.now() - start);
  } finally {
    await context.close();
  }
}

async function verifyOffline(page: Page, origin: string, observed: ReturnType<typeof observePage>, shellOnly: boolean, verifyReload?: () => Promise<void>) {
  const start = performance.now();
  const reload = await page.reload({ waitUntil: "domcontentloaded" });
  assert.equal(reload?.status(), 200);
  await waitForApplication(page, shellOnly);
  const offlineReloadMs = Math.round(performance.now() - start);
  await verifyReload?.();
  const route = new URL(deepLink.path + deepLink.query + deepLink.fragment, origin);
  const recovered = await page.goto(route.href, { waitUntil: "domcontentloaded" });
  assert.equal(recovered?.status(), 200);
  await waitForApplication(page, shellOnly);
  assert.equal(page.url(), route.href);
  assert.deepEqual(observed.errors, []);
  assert.deepEqual(observed.failedRequests, []);
  return offlineReloadMs;
}

async function chooseFile(page: Page) {
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser", { timeout: 20_000 }),
    page.getByText("Open files", { exact: true }).click({ timeout: 20_000 }),
  ]);
  return chooser;
}

async function downloadModel(page: Page, format: "glb" | "gltf") {
  const [file] = await Promise.all([
    page.waitForEvent("download", { timeout: 60_000 }),
    page.getByText(`Save as .${format}`, { exact: true }).click({ timeout: 20_000 }),
  ]);
  assert.equal(file.suggestedFilename(), `model.${format}`);
  return new Uint8Array(await Bun.file(await file.path()).arrayBuffer());
}

async function waitForMeshes(page: Page, meshCount: number) {
  await page.waitForFunction(count => {
    const world = document.querySelector(".semio-world-3d-host");
    const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]");
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]");
    return Array.isArray(meshes) && meshes.length >= count
      && Array.isArray(instances) && instances.length >= count;
  }, meshCount, { timeout: 20_000 });
}

async function verifyTransportGeometry(transport: Locator, narrow: boolean) {
  const body = transport.locator('xpath=ancestor::*[@data-slot="window-body"][1]');
  const utility = body.locator('[data-slot="utility-bar-overlay"]');
  const utilityBar = utility.locator('[data-slot="utility-bar-body"]');
  await utility.waitFor({ timeout: 20_000 });
  if (!await utilityBar.isVisible()) {
    await utility.getByRole("button", { name: "Utilities", exact: true }).click({ timeout: 20_000 });
  }
  await utilityBar.getByRole("button", { name: "Move", exact: true }).waitFor({ timeout: 20_000 });
  const clip = transport.getByRole("combobox", { name: "Animation clip", exact: true });
  const speed = transport.getByRole("combobox", { name: "Speed", exact: true });
  const time = transport.getByRole("slider", { name: "Time", exact: true });
  const buttons = ["Previous frame", "Play (Space)", "Next frame", "Stop and return to rest pose", "Loop"];
  const controls = [[clip, "Animation clip"], [speed, "Speed"], [time, "Time"],
    ...buttons.map(label => [transport.getByRole("button", { name: label, exact: true }), label] as const)] as const;
  for (const [control, name] of controls) {
    if (narrow) await control.scrollIntoViewIfNeeded({ timeout: 20_000 });
    const reachable = await control.evaluate(element => {
      const rect = element.getBoundingClientRect();
      const transport = element.closest<HTMLElement>('[data-slot="rig-transport"]')!;
      const body = element.closest('[data-slot="window-body"]')!;
      const scrollport = transport.getBoundingClientRect();
      const windowRect = body.getBoundingClientRect();
      const left = Math.max(0, windowRect.left, scrollport.left + transport.clientLeft);
      const top = Math.max(0, windowRect.top, scrollport.top + transport.clientTop);
      const right = Math.min(innerWidth, windowRect.right, scrollport.left + transport.clientLeft + transport.clientWidth);
      const bottom = Math.min(innerHeight, windowRect.bottom, scrollport.top + transport.clientTop + transport.clientHeight);
      const centre = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2);
      const covered = [...body.querySelectorAll('[data-slot="utility-bar-overlay"], [data-window-frame-chip][data-dock="bottom"]')]
        .some(chrome => {
          if (chrome.closest('[data-slot="window-body"]') !== body || getComputedStyle(chrome).visibility !== "visible") return false;
          const overlay = chrome.getBoundingClientRect();
          return Math.min(rect.right, overlay.right) - Math.max(rect.left, overlay.left) > 1
            && Math.min(rect.bottom, overlay.bottom) - Math.max(rect.top, overlay.top) > 1;
        });
      return rect.width >= 12 && rect.height >= 20 && rect.left >= left - 1 && rect.top >= top - 1
        && rect.right <= right + 1 && rect.bottom <= bottom + 1 && !!centre && element.contains(centre) && !covered;
    }, undefined, { timeout: 20_000 });
    assert.ok(reachable, `${name} is clipped or covered at the ${narrow ? "narrow" : "desktop"} viewport`);
  }
  await speed.click({ timeout: 20_000 });
  await speed.press("Escape");
}

async function checkDemoAsset(bytes: Uint8Array) {
  const { issues } = await validateBytes(bytes, { format: "glb" });
  assert.equal(issues.numErrors, 0, JSON.stringify(issues.messages));
  const io = new NodeIO().registerExtensions([KHRMaterialsClearcoat, KHRMaterialsEmissiveStrength]);
  const root = (await io.readBinary(bytes)).getRoot();
  assert.equal(root.listNodes().length, demoInput.nodes);
  assert.equal(root.listMeshes().length, demoInput.meshes);
  assert.equal(root.listMeshes().flatMap(mesh => mesh.listPrimitives()).length, demoInput.primitives);
  assert.equal(root.listMaterials().length, demoInput.materials);
  assert.deepEqual(root.listAnimations().map(clip => ({ name: clip.getName(), channels: clip.listChannels().length })), demoInput.animations);
  assert.equal(root.listTextures().length, demoInput.textures);
  assert.deepEqual(root.listExtensionsUsed().map(extension => extension.extensionName).sort(), demoInput.extensionsUsed);
  return root.listTextures().map(texture => {
    const bytes = texture.getImage();
    assert.ok(bytes?.length, "Demo texture has no embedded bytes");
    return createHash("sha256").update(bytes).digest("hex");
  });
}

async function checkSourceDemo() {
  return checkDemoAsset(await readFile(resolve(demoAssets, "🧊️demo.glb")));
}

async function verifyDemo(page: Page) {
  const expectedTextures = await checkSourceDemo();
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const emptyPreview = await canvas.screenshot({ timeout: 20_000 });
  const fixture = page.getByRole("combobox", { name: "Example", exact: true });
  await fixture.click({ timeout: 20_000 });
  await page.getByRole("option", { name: "Demo", exact: true }).click({ timeout: 20_000 });
  const start = performance.now();
  await page.getByText("lantern", { exact: true }).first().waitFor({ timeout: 45_000 });
  const transport = page.getByRole("group", { name: "Animation and cameras" }).first();
  await transport.getByRole("button", { name: "Play (Space)", exact: true }).waitFor({ timeout: 20_000 });
  await waitForMeshes(page, demoInput.meshes);
  assert.notDeepEqual(await canvas.screenshot({ timeout: 20_000 }), emptyPreview, "Demo did not change the rendered view");
  const readyMs = Math.round(performance.now() - start);
  assert.deepEqual(await checkDemoAsset(await downloadModel(page, "glb")), expectedTextures);
  return readyMs;
}

async function verifyLargeReopen(browser: Browser, origin: string) {
  const { largeReopenInputs, verifyLargeReopenExport } = await import("./pages-large-fixture.ts");
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
  try {
    const page = await context.newPage();
    const { errors, failedRequests } = observePage(page, origin);
    assert.equal((await page.goto(origin, { waitUntil: "domcontentloaded" }))?.status(), 200);
    await waitForApplication(page, false);
    await dismissPreviewNotice(page);
    const demoReadyMs = await verifyDemo(page);
    const cases: { name: string; bytes: number; openMs: number; reopenMs: number }[] = [];
    for await (const input of largeReopenInputs()) {
      const fixtureNode = page.getByText(input.name, { exact: true }).first();
      const chooser = await chooseFile(page);
      const opening = performance.now();
      await chooser.setFiles({ name: `${input.name}.glb`, mimeType: "model/gltf-binary", buffer: input.bytes });
      await fixtureNode.waitFor({ timeout: 90_000 });
      const openMs = Math.round(performance.now() - opening);
      await verifyLargeReopenExport(await downloadModel(page, "glb"), input.name, input.imageDigest);
      const reopening = performance.now();
      assert.equal((await page.reload({ waitUntil: "domcontentloaded" }))?.status(), 200);
      await waitForApplication(page, false);
      await fixtureNode.waitFor({ timeout: 90_000 });
      const reopenMs = Math.round(performance.now() - reopening);
      await dismissPreviewNotice(page);
      await verifyLargeReopenExport(await downloadModel(page, "glb"), input.name, input.imageDigest);
      cases.push({ name: input.name, bytes: input.bytes.length, openMs, reopenMs });
    }
    assert.deepEqual(errors, []);
    assert.deepEqual(failedRequests, []);
    return { demoReadyMs, cases };
  } finally {
    await context.close();
  }
}

async function smoke(folder: string, shellOnly: boolean) {
  const { server, origin } = await serveStaticSite(folder);
  let online = true;
  try {
    const browser = await chromium.launch({
      headless: true,
      channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
    });
    try {
      const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
      const page = await context.newPage();
      const observed = observePage(page, origin);
      const { errors, failedRequests } = observed;
      await page.addInitScript(() => performance.setResourceTimingBufferSize(2_000));
      const start = performance.now();
      const response = await page.goto(origin, { waitUntil: "domcontentloaded" });
      assert.equal(response?.status(), 200);
      try {
        await page.locator(applicationSelector(shellOnly)).first().waitFor({ state: "attached", timeout: 180_000 });
      } catch (error) {
        throw new Error(JSON.stringify({
          text: (await page.locator("body").innerText()).slice(0, 3000),
          errors,
          failedRequests,
        }), { cause: error });
      }
      const startupMs = Math.round(performance.now() - start);
      const finish = async (journey: Record<string, unknown>, verifyReload?: () => Promise<void>) => {
        await page.locator('html[data-semio-offline="ready"]').waitFor({ state: "attached", timeout: 300_000 });
        const offlineReadyMs = Math.round(performance.now() - start);
        assert.deepEqual(errors, []);
        assert.deepEqual(failedRequests, []);
        await closeStaticSite(server);
        online = false;
        await context.setOffline(true);
        await assert.rejects(fetch(origin, { headers: { connection: "close" } }), "The stand-in host still answers");
        const offlineReloadMs = await verifyOffline(page, origin, observed, shellOnly, verifyReload);
        await context.close();
        const restored = await serveStaticSite(folder);
        try {
          const deepLinkMs = await verifyDeepLink(browser, restored.origin, shellOnly);
          const largeReopen = shellOnly ? undefined : await verifyLargeReopen(browser, restored.origin);
          console.log(JSON.stringify({ startupMs, offlineReadyMs, offlineReloadMs, deepLinkMs, largeReopen, ...journey }));
        } finally {
          await closeStaticSite(restored.server);
        }
      };
      const collectNetwork = () => page.evaluate(() => {
        const entries = [...performance.getEntriesByType("navigation"), ...performance.getEntriesByType("resource")]
          .filter((entry): entry is PerformanceResourceTiming => entry instanceof PerformanceResourceTiming
            && new URL(entry.name).origin === location.origin && entry.responseEnd > 0);
        const wasm = entries.map((entry) => ({ path: new URL(entry.name).pathname, transferBytes: entry.transferSize }))
          .filter(({ path }) => path.endsWith(".wasm"));
        return {
          requests: entries.length,
          transferBytes: entries.reduce((bytes, entry) => bytes + entry.transferSize, 0),
          wasm,
        };
      });
      const startupNetwork = await collectNetwork();
      await dismissPreviewNotice(page);
      if (shellOnly) return await finish({ startupNetwork });
      const viewport = page.locator(".semio-world-3d-host").first();
      const canvas = viewport.locator("canvas").first();
      try {
        await canvas.waitFor({ state: "visible", timeout: 20_000 });
      } catch (error) {
        throw new Error(JSON.stringify({
          path: new URL(page.url()).pathname,
          text: (await page.locator("body").innerText()).slice(0, 3000),
          viewportHosts: await viewport.count(),
          canvases: await page.locator("canvas").count(),
          errors,
          failedRequests,
        }), { cause: error });
      }
      const firstViewportMs = Math.round(performance.now() - start);
      const firstViewportNetwork = await collectNetwork();
      await dismissPreviewNotice(page);
      const chooser = await chooseFile(page);
      const openStart = performance.now();
      const naturalInput = await Bun.file(resolve(naturalFixtures, "sample.gltf")).arrayBuffer();
      await chooser.setFiles({
        name: "sample.gltf",
        mimeType: "model/gltf+json",
        buffer: Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from(naturalInput)]),
      });
      await page.getByText("root", { exact: true }).first().waitFor({ timeout: 20_000 });
      const openMs = Math.round(performance.now() - openStart);
      const exportGlb = async () => {
        const bytes = await downloadModel(page, "glb");
        const decoder = new TextDecoder();
        const header = new DataView(bytes.buffer);
        assert.equal(decoder.decode(bytes.subarray(0, 4)), "glTF");
        assert.equal(header.getUint32(4, true), 2);
        assert.equal(header.getUint32(8, true), bytes.byteLength);
        assert.equal(header.getUint32(16, true), 0x4e4f534a);
        const report = await validateBytes(bytes, { format: "glb" });
        assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
        const gltf: { nodes?: { name?: string; translation?: number[] }[]; meshes?: unknown[] } = JSON.parse(decoder.decode(bytes.subarray(20, 20 + header.getUint32(12, true))));
        return { data: bytes, nodes: gltf.nodes ?? [], meshes: gltf.meshes?.length ?? 0 };
      };
      const before = await exportGlb();
      assert.equal(before.nodes.length, 1);
      assert.equal(before.nodes[0]?.name, "root");
      assert.deepEqual(before.nodes[0]?.translation, [1, 2, 3]);
      await page.getByText("root", { exact: true }).first().click({ timeout: 20_000 });
      const positionX = page.getByLabel("Position X", { exact: true });
      const originalPosition = [1, 2, 3];
      const editedPosition = [7.25, 2, 3];
      const verifyPosition = async (position: number[]) => {
        assert.deepEqual((await exportGlb()).nodes.find(node => node.name === "root")?.translation, position);
      };
      await positionX.fill("7.25", { timeout: 20_000 });
      await positionX.press("Enter");
      await positionX.blur();
      await verifyPosition(editedPosition);
      await positionX.fill("13", { timeout: 20_000 });
      await positionX.press("Escape");
      await positionX.blur();
      await verifyPosition(editedPosition);
      await page.keyboard.press("ControlOrMeta+z");
      await verifyPosition(originalPosition);
      await page.keyboard.press("ControlOrMeta+Shift+z");
      await verifyPosition(editedPosition);
      await page.keyboard.press("ControlOrMeta+z");
      await verifyPosition(originalPosition);
      const initialPreview = (await canvas.screenshot({ timeout: 20_000 })).toString("base64");
      await page.context().setOffline(true);
      const addStart = performance.now();
      await page.getByText("Add box", { exact: true }).click({ timeout: 20_000 });
      await page.getByText("Properties", { exact: true }).first().waitFor({ timeout: 20_000 });
      await page.waitForFunction(() => {
        const world = document.querySelector(".semio-world-3d-host");
        const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]");
        const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]");
        return Array.isArray(meshes) && meshes.length > 0 && Array.isArray(instances) && instances.length > 0;
      }, undefined, { timeout: 20_000 });
      const addMs = Math.round(performance.now() - addStart);
      await page.context().setOffline(false);
      const editedPreview = (await canvas.screenshot({ timeout: 20_000 })).toString("base64");
      const changedPreviewPixels = await page.evaluate(async ({ initialPreview, editedPreview }) => {
        const samples = new OffscreenCanvas(64, 64);
        const context = samples.getContext("2d");
        if (!context) throw new Error("Cannot sample the rendered viewport");
        const sample = async (png: string) => {
          const bytes = Uint8Array.from(atob(png), value => value.charCodeAt(0));
          const image = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
          context.clearRect(0, 0, 64, 64);
          context.drawImage(image, 0, 0, 64, 64);
          image.close();
          return context.getImageData(0, 0, 64, 64).data;
        };
        const before = await sample(initialPreview);
        const after = await sample(editedPreview);
        let changed = 0;
        for (let offset = 0; offset < before.length; offset += 4) {
          const delta = Math.abs(before[offset]! - after[offset]!)
            + Math.abs(before[offset + 1]! - after[offset + 1]!)
            + Math.abs(before[offset + 2]! - after[offset + 2]!);
          if (delta >= 48) changed++;
        }
        return changed;
      }, { initialPreview, editedPreview });
      assert.ok(changedPreviewPixels >= 24, `Adding a box changed only ${changedPreviewPixels} viewport samples`);
      const after = await exportGlb();
      assert.equal(after.nodes.length, before.nodes.length + 1);
      assert.equal(after.meshes, before.meshes + 1);
      await page.getByText("Animate translation", { exact: true }).click({ timeout: 20_000 });
      const transport = page.getByRole("group", { name: "Animation and cameras" }).first();
      await transport.getByRole("button", { name: "Play (Space)", exact: true }).click({ timeout: 20_000 });
      await page.waitForFunction(() => {
        const time = document.querySelector('[data-slot="rig-transport"] [role="slider"][aria-label="Time"]');
        return Number(time?.getAttribute("aria-valuenow")) > 0;
      }, undefined, { timeout: 20_000 });
      await transport.getByRole("button", { name: "Pause (Space)", exact: true }).click({ timeout: 20_000 });
      await transport.getByRole("button", { name: "Play (Space)", exact: true }).waitFor({ timeout: 20_000 });
      const pausedTime = await page.evaluate(async () => {
        const time = () => document.querySelector('[data-slot="rig-transport"] [role="slider"][aria-label="Time"]')?.getAttribute("aria-valuenow");
        const before = time();
        await new Promise(resolve => setTimeout(resolve, 150));
        return { before, after: time() };
      });
      assert.equal(typeof pausedTime.before, "string");
      assert.equal(pausedTime.before, pausedTime.after);
      const desktop = page.viewportSize()!;
      await verifyTransportGeometry(transport, false);
      await page.setViewportSize({ width: 375, height: 740 });
      try {
        await verifyTransportGeometry(transport, true);
      } finally {
        await page.setViewportSize(desktop);
      }
      const animated = await exportGlb();
      const clips = (await new NodeIO().readBinary(animated.data)).getRoot().listAnimations();
      assert.equal(clips.length, 1);
      const [sampler] = clips[0]!.listSamplers();
      assert.equal(sampler?.getInterpolation(), "LINEAR");
      assert.deepEqual(Array.from(sampler?.getInput()?.getArray() ?? []), [0, 1]);
      const translations = Array.from(sampler?.getOutput()?.getArray() ?? []);
      assert.equal(translations.length, 6);
      assert.equal(translations[3]! - translations[0]!, 1);
      assert.deepEqual(translations.slice(1, 3), translations.slice(4, 6));
      const addRotation = page.getByRole("textbox", { name: /^Add rotation channel.*node name or number$/i });
      await addRotation.fill("root", { timeout: 20_000 });
      await addRotation.press("Enter");
      await page.getByText("Channel 1: target node number", { exact: true }).waitFor({ timeout: 20_000 });
      const combined = (await new NodeIO().readBinary((await exportGlb()).data)).getRoot().listAnimations();
      assert.equal(combined.length, 1);
      const tracks = combined[0]!.listChannels();
      assert.deepEqual(tracks.map(track => track.getTargetPath()), ["translation", "rotation"]);
      assert.deepEqual(Array.from(tracks[0]!.getSampler()?.getOutput()?.getArray() ?? []), translations);
      assert.equal(tracks[1]!.getTargetNode()?.getName(), "root");
      await page.getByText("root", { exact: true }).first().click({ timeout: 20_000 });
      await page.getByText("Animate rotation", { exact: true }).click({ timeout: 20_000 });
      await page.getByText("Delete animation", { exact: true }).waitFor({ timeout: 20_000 });
      await page.getByText("root", { exact: true }).first().click({ timeout: 20_000 });
      await page.getByText("Animate scale", { exact: true }).click({ timeout: 20_000 });
      await page.getByText("Delete animation", { exact: true }).waitFor({ timeout: 20_000 });
      const readClips = async () => {
        const { data } = await exportGlb();
        return (await new NodeIO().readBinary(data)).getRoot().listAnimations().map(clip => ({
          path: clip.listChannels()[0]?.getTargetPath(),
          values: Array.from(clip.listSamplers()[0]?.getOutput()?.getArray() ?? []),
        }));
      };
      const transforms = await readClips();
      assert.deepEqual(transforms.map(clip => clip.path), ["translation", "rotation", "scale"]);
      const rotations = transforms[1]!.values;
      const expectedRotation = [0, 0, 0, 1, 0, Math.SQRT1_2, 0, Math.SQRT1_2];
      assert.equal(rotations.length, expectedRotation.length);
      assert.ok(rotations.every((value, index) => Math.abs(value - expectedRotation[index]!) < 1e-6));
      assert.deepEqual(transforms[2]?.values, [1, 1, 1, 1.5, 1.5, 1.5]);
      await page.getByText("Delete animation", { exact: true }).click({ timeout: 20_000 });
      await page.getByText("Delete animation", { exact: true }).waitFor({ state: "hidden", timeout: 20_000 });
      assert.deepEqual(await readClips(), transforms.slice(0, 2));
      const { archive, positions, colors, vertexAttributes, texture, textureDimensions } = await archiveInput();
      const archiveChooser = await chooseFile(page);
      const archiveOpenStart = performance.now();
      await archiveChooser.setFiles({ name: "triangle.zip", mimeType: "application/zip", buffer: archive });
      await page.getByText("moved", { exact: true }).first().waitFor({ timeout: 20_000 });
      const archiveOpenMs = Math.round(performance.now() - archiveOpenStart);
      const unpacked = await exportGlb();
      assert.equal(unpacked.meshes, 1);
      assert.deepEqual(unpacked.nodes.map(node => node.name), ["moved"]);
      const unpackedRoot = (await new NodeIO().readBinary(unpacked.data)).getRoot();
      const unpackedPositions = unpackedRoot.listMeshes()[0]?.listPrimitives()[0]?.getAttribute("POSITION")?.getArray();
      const unpackedColors = unpackedRoot.listMeshes()[0]?.listPrimitives()[0]?.getAttribute("COLOR_0")?.getArray();
      assert.deepEqual(Array.from(unpackedColors ?? []), Array.from(colors));
      assert.deepEqual(Array.from(unpackedPositions ?? []), [0, 0, 0, 1, 0, 0, 0, 1, 0]);
      assert.equal(unpackedRoot.listAnimations().length, 0);
      assert.deepEqual(Buffer.from(unpackedRoot.listTextures()[0]?.getImage() ?? []), texture);
      await page.getByText("Resources", { exact: true }).click({ timeout: 20_000 });
      await page.getByText("Header sample", { exact: true }).first().click({ timeout: 20_000 });
      const thumbnail = page.getByRole("img", { name: "Header sample", exact: true });
      await thumbnail.waitFor({ state: "visible", timeout: 20_000 });
      const previewDimensions = await thumbnail.evaluate(async image => {
        if (!(image instanceof HTMLImageElement)) throw new Error("Expected an image thumbnail");
        await image.decode();
        return [image.naturalWidth, image.naturalHeight];
      }, undefined, { timeout: 20_000 });
      assert.deepEqual(previewDimensions, textureDimensions);
      const jsonBytes = await downloadModel(page, "gltf");
      const jsonReport = await validateBytes(jsonBytes, { format: "gltf" });
      assert.equal(jsonReport.issues.numErrors, 0, JSON.stringify(jsonReport.issues.messages));
      const jsonModel = JSON.parse(new TextDecoder().decode(jsonBytes));
      assert.equal(jsonModel.buffers.length, 2);
      for (const [index, original] of [positions, vertexAttributes].entries()) {
        const bufferUri = jsonModel.buffers[index].uri;
        assert.match(bufferUri, /^data:[^,]+;base64,/);
        assert.deepEqual(Buffer.from(bufferUri.split(",")[1], "base64"), original);
      }
      const imageUri = jsonModel.images[0].uri;
      assert.match(imageUri, /^data:image\/jpeg;base64,/);
      assert.deepEqual(Buffer.from(imageUri.split(",")[1], "base64"), texture);
      const rejectedInput = page.locator('[data-notice-code="gltf.finding.invalid-document"], [data-notice-code="shell.documentTransfer.import-failed"]').first();
      await (await chooseFile(page)).setFiles(resolve(naturalFixtures, "invalid.gltf"));
      await rejectedInput.waitFor({ timeout: 20_000 });
      await rejectedInput.getByRole("button", { name: /^Close:/ }).click();
      await rejectedInput.waitFor({ state: "hidden", timeout: 20_000 });
      assert.deepEqual((await exportGlb()).data, unpacked.data);
      await (await chooseFile(page)).setFiles({ name: "truncated.glb", mimeType: "model/gltf-binary", buffer: await truncatedGlb() });
      await rejectedInput.waitFor({ timeout: 20_000 });
      assert.deepEqual((await exportGlb()).data, unpacked.data);
      const dropStarted = performance.now();
      const target = await canvas.evaluate((surface, base64) => {
        const bytes = Uint8Array.from(atob(base64), value => value.charCodeAt(0));
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(new File([bytes], "root.glb", { type: "model/gltf-binary" }));
        const bounds = surface.getBoundingClientRect();
        const options = { bubbles: true, cancelable: true, dataTransfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
        const windowId = surface.closest('[data-slot="window"]')?.id;
        surface.dispatchEvent(new DragEvent("dragover", options));
        const accepted = !surface.dispatchEvent(new DragEvent("drop", options));
        return { accepted, windowId };
      }, Buffer.from(before.data).toString("base64"));
      assert.equal(target.accepted, true);
      assert.ok(target.windowId);
      await page.getByText("root", { exact: true }).first().waitFor({ timeout: 20_000 });
      await page.getByText("moved", { exact: true }).first().waitFor({ state: "hidden", timeout: 20_000 });
      assert.equal(await canvas.evaluate(surface => surface.closest('[data-slot="window"]')?.id), target.windowId);
      const dropGlbMs = Math.round(performance.now() - dropStarted);
      const dropped = await exportGlb();
      assert.deepEqual(dropped.nodes, before.nodes);
      assert.equal(dropped.meshes, before.meshes);
      await page.getByText("Add sphere", { exact: true }).click({ timeout: 20_000 });
      await page.getByText("sphere", { exact: true }).first().waitFor({ timeout: 20_000 });
      const editedDrop = await exportGlb();
      assert.equal(editedDrop.nodes.length, dropped.nodes.length + 1);
      assert.equal(editedDrop.meshes, dropped.meshes + 1);
      const roles = page.getByRole("group", { name: "Surface role", exact: true });
      const roleStart = performance.now();
      for (const role of ["Viewer", "Editor"]) {
        await roles.getByRole("button", { name: role, exact: true }).click({ timeout: 20_000 });
        await roles.and(page.locator(':not([aria-busy="true"])')).getByRole("button", {
          name: role, exact: true, pressed: true,
        }).waitFor({ timeout: 45_000 });
        await canvas.waitFor({ timeout: 20_000 });
        await waitForMeshes(page, editedDrop.meshes);
      }
      await page.getByText("sphere", { exact: true }).first().waitFor({ timeout: 20_000 });
      const roleSwitchMs = Math.round(performance.now() - roleStart);
      const afterRoleSwitch = await exportGlb();
      assert.deepEqual(afterRoleSwitch.nodes, editedDrop.nodes);
      assert.equal(afterRoleSwitch.meshes, editedDrop.meshes);
      await finish({
        startupNetwork, firstViewportMs, firstViewportNetwork, openMs, addMs, archiveOpenMs, dropGlbMs, roleSwitchMs,
        changedPreviewPixels, beforeBytes: before.data.byteLength, editedBytes: after.data.byteLength,
        animatedBytes: animated.data.byteLength, archiveBytes: archive.byteLength, unpackedBytes: unpacked.data.byteLength,
        translations, persistedNodes: editedDrop.nodes.length,
      }, async () => {
        await page.getByText("sphere", { exact: true }).first().waitFor({ timeout: 20_000 });
        const restored = await exportGlb();
        assert.deepEqual(restored.nodes, editedDrop.nodes);
        assert.equal(restored.meshes, editedDrop.meshes);
      });
    } finally {
      await browser.close();
    }
  } finally {
    if (online) await closeStaticSite(server);
  }
}

if (process.argv[2] === "--check-demo-input") {
  console.log(JSON.stringify({ embeddedTextureDigests: await checkSourceDemo() }));
} else if (process.argv[2] === "--check-archive-input") {
  const { manifest, positions, vertexAttributes, texture, archive } = await archiveInput();
  const report = await validateBytes(manifest, {
    format: "gltf",
    externalResourceFunction: async uri => {
      const path = new URL(uri, "https://package.invalid/").pathname;
      if (path === "/resources/colors.bin") return vertexAttributes;
      if (path === "/resources/header.jpg") return texture;
      assert.equal(path, "/resources/positions.bin");
      return positions;
    },
  });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  await mkdir(generated, { recursive: true });
  await writeFile(resolve(generated, "triangle.zip"), archive);
  const invalid = await truncatedGlb();
  const malformed = await validateBytes(invalid, { format: "glb" });
  assert.equal(malformed.issues.numErrors, 1, JSON.stringify(malformed.issues.messages));
  assert.ok(malformed.issues.messages.some(issue => issue.code === "BUFFER_BYTE_LENGTH_MISMATCH"));
  await writeFile(resolve(generated, "truncated.glb"), invalid);
} else {
  const folder = resolve(process.argv[2] ?? "../gltf.semio-tech.com"), shellOnly = process.argv[3] === "--shell-only";
  const { checkout, receiptSha256 } = await verifyPublication(folder, shellOnly);
  if (!checkout && !shellOnly) await rm(verified, { force: true });
  await smoke(folder, shellOnly);
  if (!checkout && !shellOnly) {
    await mkdir(generated, { recursive: true });
    await writeFile(verified, `${receiptSha256}\n`);
  }
  console.log(`Verified ${checkout ? "checkout" : "candidate"} with receipt ${receiptSha256}`);
}
