import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream, existsSync } from "node:fs";
import type { Server } from "node:http";
import { mkdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { availableParallelism, loadavg, userInfo } from "node:os";
import { relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { NodeIO, type Root } from "@gltf-transform/core";
import { KHRMaterialsClearcoat, KHRMaterialsEmissiveStrength } from "@gltf-transform/extensions";
import { unzipSync, zipSync } from "fflate";
import { validateBytes } from "gltf-validator";
import type { Browser, Locator, Page } from "playwright";
import sharp from "sharp";
import deepLink from "./pages-deep-link.json" with { type: "json" };
import sourceEdit from "./pages-source-input.json" with { type: "json" };
import { fixtureGlb } from "./glb-fixture.mjs";
import { basisuInput, basisuSidecarInput, verifyBasisuExport } from "./pages-basisu-fixture.ts";
import { meshoptInput, verifyMeshoptOutput } from "./pages-meshopt-fixture.ts";
import { verifyDroppedFileReadCancellation } from "./pages-cancel-read.ts";
import { optionalWebpInputs, verifyOptionalWebpExport } from "./pages-webp-fixture.ts";
import { makeMeshoptFallbackInput, verifyMeshoptFallbackExport } from "./pages-meshopt-fallback.ts";
import { morphInput, verifyMorphExport } from "./pages-morph-fixture.ts";
import { checkSceneAuthoringOracle, sceneAuthoring, verifyAuthoredScene } from "./pages-scene-authoring.ts";
import { makeTexturedStrokes } from "./pages-stroke-textures.ts";
import { rejectPreviewPngOnce } from "./pages-image-retry.ts";
import { verifyAnimationPreview } from "./pages-animation-preview.ts";
import { makeVariantFixture } from "./pages-variant-fixture.ts";
import { makeRigOwnerInputs } from "./pages-rig-owner-input.ts";
import { makeSkinPagesInput } from "./pages-skin-fixture.ts";
import { makeLargeThumbnailInputs } from "./large-scene-thumbnail-oracle.ts";
import { makeOpaqueGlbInput } from "./opaque-glb-proof.ts";
import { comparePunctualLightFrames } from "./pages-light-pixels.ts";
import responsiveLaw from "./pages-responsive-law.json" with { type: "json" };
import { losePreviewContext } from "./pages-context-loss.ts";

const managedBrowserCache = resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
if (!process.env.PLAYWRIGHT_BROWSERS_PATH && existsSync(managedBrowserCache)) {
  process.env.PLAYWRIGHT_BROWSERS_PATH = managedBrowserCache;
}
const { chromium } = await import("playwright");

const distributionModule = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution");
const siteModule = resolve(distributionModule, "🌐️static-site");
const gltfSite = resolve("✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🌐️site/🔣️.json");
const { closeStaticSite, serveStaticSite } = await import(resolve(siteModule, "🗄️host/🟦️.ts"));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const verified = resolve(generated, "verified-release.sha256");
const gltf = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any");
const naturalFixtures = resolve(gltf, "✏️editor/🧪️tests/🧫️fixtures/📂️natural");
const basisuFixture = resolve(gltf, "🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json");
const meshoptFixture = resolve(gltf, "🚪️io/📤️export/🧪️tests/🔬️unit/meshopt-unlit.json");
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
  const buffer = triangle.buffers.push({ uri: "resources/unused/../colo%72s.bin", byteLength: vertexAttributes.length }) - 1;
  const bufferView = triangle.bufferViews.push({ buffer, byteLength: colors.length }) - 1;
  const accessor = triangle.accessors.push({ bufferView, componentType: 5121, normalized: true, count: 3, type: "VEC4" }) - 1;
  const uvView = triangle.bufferViews.push({ buffer, byteOffset: colors.length, byteLength: textureCoordinates.length }) - 1;
  const uvAccessor = triangle.accessors.push({ bufferView: uvView, componentType: 5126, count: 3, type: "VEC2" }) - 1;
  const primitive = triangle.meshes[0].primitives[0];
  primitive.attributes.COLOR_0 = accessor;
  primitive.attributes.TEXCOORD_0 = uvAccessor;
  primitive.material = 0;
  triangle.images = [{ name: "Header sample", uri: "./resources/header%2Ejpg" }];
  triangle.textures = [{ source: 0 }];
  triangle.materials = [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 } } }];
  const { cases } = await Bun.file(resolve(gltf, "🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/jpeg-dimensions.json")).json();
  const textureFixture = cases.find((item: { name: string }) => item.name === "fill-before-frame");
  assert.ok(textureFixture);
  const texture = Buffer.from(textureFixture.base64, "base64");
  const textureDimensions: [number, number] = textureFixture.expected;
  triangle.buffers[0].uri = "./resources/po%73itions.bin?revision=1#data";
  Object.assign(triangle.accessors[0], { min: [0, 0, 0], max: [1, 1, 0] });
  const manifest = new TextEncoder().encode(JSON.stringify(triangle));
  const spare = new TextEncoder().encode(JSON.stringify({
    asset: { version: "2.0" },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ name: "Unselected package document" }],
  }));
  const archive = Buffer.from(zipSync({
    "model/a/nested.gltf": spare,
    "model/z-spare.gltf": spare,
    "model/triangle.gltf": manifest,
    "model/resources/positions.bin": positions,
    "model/resources/colors.bin": vertexAttributes,
    "model/resources/header.jpg": texture,
  }));
  return { manifest, positions, colors, vertexAttributes, texture, textureDimensions, archive };
}

async function mixedArchiveInput() {
  const { manifest, positions, colors, vertexAttributes, texture } = await archiveInput();
  const document = JSON.parse(new TextDecoder().decode(manifest));
  document.buffers[0].uri = "positions.bin";
  document.buffers[1].uri = "colors.bin";
  document.images[0].uri = "header.jpg";
  const root = Buffer.from(JSON.stringify(document));
  const distractor = Buffer.from(JSON.stringify({ asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ name: "Unselected mixed document" }] }));
  const archive = Buffer.from(zipSync({ "nested/alternative.gltf": distractor, "colors.bin": vertexAttributes, "header.jpg": texture }));
  document.nodes[0].name = "Unresolved image model";
  const missingImageRoot = Buffer.from(JSON.stringify(document));
  const missingImageArchive = Buffer.from(zipSync({ "nested/alternative.gltf": distractor, "colors.bin": vertexAttributes }));
  return { root, distractor, positions, colors, vertexAttributes, texture, archive, missingImageRoot, missingImageArchive };
}

function verifyArchiveContents(model: Root, colors: Uint8Array, texture: Uint8Array) {
  assert.deepEqual(model.listNodes().map(node => node.getName()), ["moved"]);
  assert.equal(model.listMeshes().length, 1);
  const primitive = model.listMeshes()[0]?.listPrimitives()[0];
  assert.deepEqual(Array.from(primitive?.getAttribute("COLOR_0")?.getArray() ?? []), Array.from(colors));
  assert.deepEqual(Array.from(primitive?.getAttribute("POSITION")?.getArray() ?? []), [0, 0, 0, 1, 0, 0, 0, 1, 0]);
  assert.equal(model.listAnimations().length, 0);
  assert.deepEqual(Buffer.from(model.listTextures()[0]?.getImage() ?? []), texture);
}

async function invalidZip() {
  const { refused } = await Bun.file(resolve(naturalFixtures, "corrupt-files.json")).json() as {
    refused: { name: string; bytes: string }[];
  };
  const entry = refused.find(({ name }) => name === "not-a-zip.zip");
  assert.ok(entry);
  const bytes = Buffer.from(entry.bytes, "base64");
  assert.throws(() => unzipSync(bytes), "The corrupt archive fixture was accepted");
  return { name: entry.name, bytes };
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
    assert.ok(path.length <= 256, `Published path exceeds 256 UTF-16 code units: ${file.path}`);
    const withinFolder = relative(folder, path).replaceAll("\\", "/");
    assert.equal(withinFolder, file.path);
    assert.ok(!withinFolder.split("/").includes(".."));
    assert.equal((await stat(path)).size, file.bytes, file.path);
    assert.ok(file.bytes < 100_000_000, file.path);
    assert.equal(await digestOf(path), file.sha256, file.path);
    if (!file.path.endsWith(".gz.bin")) assert.deepEqual(staticSiteFindings(await readFile(path), [userInfo().username]), [], file.path);
  }
  const filesByPath = new Map(receipt.files.map(file => [file.path, file]));
  const release: {
    schema: string;
    kind: string;
    entry: string;
    files: { path: string; bytes: number; sha256: string; content?: { bytes: number }; start?: boolean }[];
  } = await Bun.file(resolve(folder, "semio-release.json")).json();
  assert.equal(release.schema, "semio.release/v1");
  const offlinePaths = new Set(release.files.map(file => file.path));
  assert.equal(offlinePaths.size, release.files.length);
  assert.deepEqual(
    receipt.files.filter(file => !offlinePaths.has(file.path)).map(file => file.path).sort(),
    [".nojekyll", "semio-offline.js", "semio-release.json"],
    "The offline manifest and promotion receipt must cover the same application files",
  );
  for (const path of [release.entry, "index.html", "404.html"]) {
    assert.ok(release.files.some(file => file.path === path && file.start === true), `Missing offline startup file: ${path}`);
  }
  const sizes = {
    total: 0, javascript: 0, wasmPublished: 0, wasmKnownDecoded: 0, wasmMissingDecodedSize: 0,
    other: 0, startupPublished: 0,
  };
  for (const file of release.files) {
    const listedFile = filesByPath.get(file.path);
    assert.ok(listedFile, file.path);
    assert.equal(file.bytes, listedFile.bytes, file.path);
    assert.equal(file.sha256, listedFile.sha256, file.path);
    if (file.start) sizes.startupPublished += file.bytes;
    if (file.path.endsWith(".wasm.gz.bin")) {
      sizes.wasmPublished += file.bytes;
      if (file.content) sizes.wasmKnownDecoded += file.content.bytes;
      else sizes.wasmMissingDecodedSize += 1;
    } else if (file.path.endsWith(".wasm")) {
      sizes.wasmPublished += file.bytes;
      sizes.wasmKnownDecoded += file.bytes;
    }
  }
  for (const file of receipt.files) {
    sizes.total += file.bytes;
    if (/\.(?:js|mjs)$/u.test(file.path)) sizes.javascript += file.bytes;
  }
  sizes.other = sizes.total - sizes.javascript - sizes.wasmPublished;
  if (!shellOnly) {
    const { budgetBytes } = await Bun.file(gltfSite).json() as { budgetBytes: number };
    assert.equal(release.kind, "release");
    assert.ok(Number.isSafeInteger(budgetBytes) && budgetBytes > 0);
    assert.ok(sizes.total <= budgetBytes, `Published site uses ${sizes.total} bytes of its ${budgetBytes} byte budget`);
  }
  console.log(JSON.stringify({ stage: "publication", releaseKind: release.kind, shellOnly, sizes }));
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
  return { checkout, receiptSha256, filesByPath };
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

async function corruptGlTfInputs() {
  const { initial, next, refused } = await Bun.file(resolve(naturalFixtures, "corrupt-files.json")).json() as {
    initial: { text: string; node: string };
    next: { name: string; text: string; node: string };
    refused: { name: string; bytes: string; code?: string }[];
  };
  const broken = refused.find(({ name }) => name === "syntax.gltf");
  assert.ok(broken?.code);
  const bytes = Buffer.from(broken.bytes, "base64");
  for (const fixture of [initial, next]) {
    const report = await validateBytes(Buffer.from(fixture.text), { format: "gltf" });
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  }
  assert.ok((await validateBytes(bytes, { format: "gltf" })).issues.numErrors > 0);
  return { initial, next, broken: { ...broken, code: broken.code, bytes } };
}

async function verifyGermanFileRecovery(page: Page) {
  const { initial, next, broken } = await corruptGlTfInputs();
  const open = async (name: string, buffer: Buffer) => {
    await (await chooseFile(page, deepLink.openFiles)).setFiles({ name, buffer, mimeType: "model/gltf+json" });
  };
  const checkSavedNode = async (name: string) => {
    const bytes = await downloadModel(page, "glb", deepLink.saveGlb);
    const report = await validateBytes(bytes, { format: "glb" });
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
    const document = await new NodeIO().readBinary(bytes);
    assert.deepEqual(document.getRoot().listNodes().map(node => node.getName()), [name]);
  };
  await dismissPreviewNotice(page);
  await open("before.gltf", Buffer.from(initial.text));
  await page.getByText(initial.node, { exact: true }).first().waitFor({ timeout: 20_000 });
  await open(broken.name, broken.bytes);
  const refusal = page.locator(`[data-notice-code="${broken.code}"]`).first();
  await refusal.waitFor({ timeout: 20_000 });
  assert.ok((await refusal.innerText()).includes(deepLink.invalidDocument.replace("{file}", broken.name)));
  await checkSavedNode(initial.node);
  await open(next.name, Buffer.from(next.text));
  await page.getByText(next.node, { exact: true }).first().waitFor({ timeout: 20_000 });
  await checkSavedNode(next.node);
}

async function verifyDeepLink(browser: Browser, origin: string, shellOnly: boolean) {
  const route = new URL(deepLink.path + deepLink.query + deepLink.fragment, origin);
  const context = await browser.newContext({ locale: deepLink.locale, acceptDownloads: true });
  try {
    const page = await context.newPage();
    const { errors, failedRequests } = observePage(page, origin, route);
    const start = performance.now();
    const response = await page.goto(route.href, { waitUntil: "domcontentloaded" });
    assert.equal(response?.status(), 404);
    await waitForApplication(page, shellOnly);
    if (!shellOnly) await page.getByRole("button", { name: deepLink.openFiles, exact: true }).waitFor({ timeout: 20_000 });
    assert.equal(page.url(), route.href);
    const deepLinkMs = Math.round(performance.now() - start);
    if (!shellOnly) await verifyGermanFileRecovery(page);
    assert.deepEqual(errors, []);
    assert.deepEqual(failedRequests, []);
    return deepLinkMs;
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

async function chooseFile(page: Page, label = "Open files") {
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser", { timeout: 20_000 }),
    page.getByText(label, { exact: true }).click({ timeout: 20_000 }),
  ]);
  return chooser;
}

async function downloadModel(page: Page, format: "glb" | "gltf", label = `Save as .${format}`) {
  const [file] = await Promise.all([
    page.waitForEvent("download", { timeout: 60_000 }),
    page.getByText(label, { exact: true }).click({ timeout: 20_000 }),
  ]);
  assert.equal(file.suggestedFilename(), `model.${format}`);
  return new Uint8Array(await Bun.file(await file.path()).arrayBuffer());
}

async function morphArchiveInput() {
  const fixture = await morphInput();
  const distractor = new TextEncoder().encode(JSON.stringify({
    asset: { version: "2.0" },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ name: "Nested archive distractor" }],
  }));
  const buffer = Buffer.from(zipSync({ "nested/alternative.gltf": distractor, "root.glb": fixture.bytes }));
  const expanded = unzipSync(buffer);
  assert.deepEqual(expanded["root.glb"], Uint8Array.from(fixture.bytes));
  assert.deepEqual(expanded["nested/alternative.gltf"], distractor);
  const report = await validateBytes(distractor, { format: "gltf" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  await verifyMorphExport(expanded["root.glb"]!, fixture, null);
  return { fixture, buffer };
}

async function verifyMorphAuthoring(page: Page) {
  const { fixture, buffer } = await morphArchiveInput();
  await (await chooseFile(page)).setFiles({ name: "morph-fixture.zip", mimeType: "application/zip", buffer });
  const node = page.getByText(fixture.name, { exact: true }).first();
  await node.waitFor({ timeout: 45_000 });
  await node.click({ timeout: 20_000 });
  await page.getByText("Animate morph weights", { exact: true }).click({ timeout: 20_000 });
  const key = page.getByLabel("Sampler 0 · Key 1 · Value 1", { exact: true });
  if (!await key.isVisible()) await page.getByText("Keyframes", { exact: true }).click({ timeout: 20_000 });
  await key.waitFor({ timeout: 20_000 });
  await verifyMorphExport(await downloadModel(page, "glb"), fixture, fixture.law.samples);
  await key.fill(String(fixture.law.editedSamples[3]));
  await key.press("Enter");
  await key.blur();
  await verifyMorphExport(await downloadModel(page, "glb"), fixture, fixture.law.editedSamples);
  console.log(JSON.stringify({ stage: "morph-animation-authored", targets: 2, samples: fixture.law.editedSamples }));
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

function mixedCaseDataUris(bytes: Uint8Array) {
  const original = new TextDecoder().decode(bytes);
  const updated = original.replace(/"data:([^",]*);base64,/g, '"DaTa:$1;BaSe64,');
  assert.notEqual(updated, original, "Expected embedded base64 resources in the meshopt fixture");
  return Buffer.from(updated);
}

function editedSource(before: string) {
  const name = JSON.stringify(sourceEdit.nodeBefore);
  assert.equal(before.split(name).length, 2, "Expected one node name in the source draft");
  return before.replace(name, JSON.stringify(sourceEdit.nodeAfter));
}

async function checkSourceInput() {
  const before = await readFile(resolve(naturalFixtures, "sample.gltf"), "utf8");
  const edited = editedSource(before);
  const report = await validateBytes(new TextEncoder().encode(edited), { format: "gltf" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const root = (await new NodeIO().readJSON({ json: JSON.parse(edited), resources: {} })).getRoot();
  assert.equal(root.listNodes()[0]?.getName(), sourceEdit.nodeAfter);
  assert.deepEqual(root.listNodes()[0]?.getTranslation(), [1, 2, 3]);
  const rejected = await validateBytes(new TextEncoder().encode(sourceEdit.malformedDraft), { format: "gltf" });
  assert.ok(rejected.issues.numErrors > 0, "The malformed source draft unexpectedly validated");
}

async function pasteSourceDraft(editor: Locator, dirty: Locator, text: string) {
  await editor.press("ControlOrMeta+a", { timeout: 20_000 });
  const accepted = await editor.evaluate((element, value) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text/plain", value);
    return !element.dispatchEvent(new ClipboardEvent("paste", { bubbles: true, cancelable: true, clipboardData }));
  }, text);
  assert.ok(accepted, "The Source editor did not handle the paste");
  await dirty.waitFor({ timeout: 20_000 });
  assert.equal(await editor.inputValue(), text);
}

async function verifySourceEdit(page: Page, publishedBefore: Uint8Array) {
  const sourceTab = page.getByRole("tab", { name: "Source", exact: true });
  const inspectorTab = page.getByRole("tab", { name: "Inspector", exact: true });
  await sourceTab.click({ timeout: 20_000 });
  const host = page.locator(".semio-text-editor-host:visible").first();
  const editor = host.locator('[data-text-editor-ready="true"]').getByRole("textbox");
  const apply = host.getByRole("button", { name: "Apply", exact: true });
  const discard = host.getByRole("button", { name: "Discard", exact: true });
  const dirty = host.and(page.locator('[data-dirty="true"]'));
  await editor.waitFor({ timeout: 20_000 });
  const before = await editor.inputValue();
  const edited = editedSource(before);
  JSON.parse(edited);
  await pasteSourceDraft(editor, dirty, sourceEdit.malformedDraft);
  await apply.click({ timeout: 20_000 });
  await host.getByRole("alert").waitFor({ timeout: 20_000 });
  await inspectorTab.click({ timeout: 20_000 });
  assert.deepEqual(await downloadModel(page, "glb"), publishedBefore);
  await sourceTab.click({ timeout: 20_000 });
  await host.getByRole("alert").waitFor({ timeout: 20_000 });
  assert.equal(await editor.inputValue(), sourceEdit.malformedDraft);
  await discard.click({ timeout: 20_000 });
  await dirty.waitFor({ state: "hidden", timeout: 20_000 });
  assert.equal(await editor.inputValue(), before);
  await pasteSourceDraft(editor, dirty, edited);
  await page.getByText(sourceEdit.nodeBefore, { exact: true }).first().waitFor({ timeout: 20_000 });
  await apply.click({ timeout: 20_000 });
  await page.getByText(sourceEdit.nodeAfter, { exact: true }).first().waitFor({ timeout: 45_000 });
  await dirty.waitFor({ state: "hidden", timeout: 20_000 });
  await inspectorTab.click({ timeout: 20_000 });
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

async function renderedTextureSamples(canvas: Locator, dominant: "red" | "green") {
  const channel = dominant === "red" ? 0 : 1;
  const deadline = performance.now() + 20_000;
  do {
    const png = await canvas.screenshot({ timeout: 5_000 });
    const pixels = await sharp(png).resize(64, 64, { fit: "fill" }).removeAlpha().raw().toBuffer();
    const samples = new Set<number>();
    for (let i = 0; i < pixels.length; i += 3) {
      if (pixels[i + channel]! - Math.max(pixels[i + 1 - channel]!, pixels[i + 2]!) >= 48) samples.add(i);
    }
    if (samples.size >= 24) return samples;
  } while (performance.now() < deadline);
  throw new Error(`The viewport did not render the expected ${dominant} texture`);
}

async function verifyOptionalWebp(page: Page) {
  const world = page.locator(".semio-world-3d-host").first();
  const canvas = world.locator("canvas").first();
  const previous = await world.getAttribute("data-meshes-json", { timeout: 20_000 });
  const renders = [];
  for (const input of await optionalWebpInputs()) {
    const chooser = await chooseFile(page);
    await chooser.setFiles({ name: `${input.name}.glb`, mimeType: "model/gltf-binary", buffer: input.bytes });
    await page.getByText(input.name, { exact: true }).first().waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 1);
    if (renders.length === 0) {
      await page.waitForFunction(value => {
        const current = document.querySelector(".semio-world-3d-host")?.getAttribute("data-meshes-json");
        return typeof current === "string" && current !== value;
      }, previous, { timeout: 20_000 });
    }
    const samples = await renderedTextureSamples(canvas, input.dominant);
    await verifyOptionalWebpExport(await downloadModel(page, "glb"), input);
    renders.push({ samples, dominant: input.dominant });
  }
  const [preferred, recovered] = renders;
  assert.ok(preferred && recovered);
  assert.equal(preferred.dominant, "red");
  assert.equal(recovered.dominant, "green");
  const sharedPixels = [...preferred.samples].filter(sample => recovered.samples.has(sample)).length;
  assert.ok(sharedPixels >= 12, "Preferred WebP and core PNG did not render on the same triangle");
  return sharedPixels;
}

async function verifySceneAuthoring(page: Page, initial: Uint8Array) {
  await verifyAuthoredScene(initial, "base");
  const check = async (stage: "base" | "camera" | "light") => {
    await verifyAuthoredScene(await downloadModel(page, "glb"), stage);
  };
  const undo = async () => {
    await page.keyboard.press("ControlOrMeta+z");
    await check("base");
  };
  const redo = async (stage: "camera" | "light") => {
    await page.keyboard.press("ControlOrMeta+Shift+z");
    await check(stage);
  };
  const camera = page.getByRole("group", { name: "Animation and cameras", exact: true })
    .getByRole("combobox", { name: "Camera", exact: true });
  const authoredCamera = page.getByRole("option", { name: sceneAuthoring.camera.node, exact: true });
  const requireCameraChoice = async () => {
    await camera.click({ timeout: 20_000 });
    await authoredCamera.waitFor({ timeout: 20_000 });
    await page.keyboard.press("Escape");
    await authoredCamera.waitFor({ state: "hidden", timeout: 20_000 });
  };

  await page.getByText(sceneAuthoring.camera.action, { exact: true }).click({ timeout: 20_000 });
  await check("camera");
  await requireCameraChoice();
  await undo();
  await redo("camera");
  await requireCameraChoice();
  await undo();

  const addLight = page.getByText(sceneAuthoring.light.action, { exact: true });
  if (!await addLight.isVisible()) await page.locator(".semio-world-3d-host").first().press("Escape");
  await addLight.click({ timeout: 20_000 });
  await check("light");
  await undo();
  await redo("light");
  await undo();
  console.log(JSON.stringify({ stage: "scene-authoring", camera: sceneAuthoring.camera.projection, light: sceneAuthoring.light.kind }));
}

async function verifyKeyboardCameraWithSelection(page: Page, expectedTarget: number[]) {
  const panel = page.getByLabel("Position X", { exact: true });
  const world = page.locator(".semio-world-3d-host").first();
  const attribute = "data-viewport-camera-json";
  const camera = async () => JSON.parse((await world.getAttribute(attribute))!) as { position: number[]; target: number[] };
  const waitForMove = async (previous: number[], field: "position" | "target") => {
    await page.waitForFunction(({ previous, field, attribute }) => {
      const reading = document.querySelector(".semio-world-3d-host")?.getAttribute(attribute);
      return reading !== null && reading !== undefined && JSON.stringify(JSON.parse(reading)[field]) !== JSON.stringify(previous);
    }, { previous, field, attribute }, { timeout: 15_000 });
  };
  await panel.waitFor({ timeout: 20_000 });
  const baseline = await downloadModel(page, "glb");
  const original = await camera();
  await world.press("Alt+ArrowRight");
  await waitForMove(original.position, "position");
  const orbited = await camera();
  assert.deepEqual(orbited.target, original.target);
  await world.press("Alt+Shift+ArrowUp");
  await waitForMove(orbited.target, "target");
  await world.press("Shift+2");
  await page.waitForFunction(({ attribute, expectedTarget }) => {
    const reading = document.querySelector(".semio-world-3d-host")?.getAttribute(attribute);
    if (!reading) return false;
    const target = JSON.parse(reading).target as number[];
    return target.length === 3 && target.every((value, axis) => Math.abs(value - expectedTarget[axis]!) < 1e-4);
  }, { attribute, expectedTarget }, { timeout: 15_000 });
  await panel.waitFor({ timeout: 20_000 });
  assert.deepEqual(await downloadModel(page, "glb"), baseline);
}

async function verifyPictureReplacement(page: Page, input: Awaited<ReturnType<typeof makeTexturedStrokes>>) {
  const image = page.getByText("Stroke base", { exact: true }).first();
  if (!await image.isVisible()) await page.getByText("Resources", { exact: true }).first().click({ timeout: 20_000 });
  await image.click({ timeout: 20_000 });
  const stale = await chooseFile(page, "Replace from a file");

  await page.getByText(input.name, { exact: true }).first().click({ timeout: 20_000 });
  await verifyKeyboardCameraWithSelection(page, input.focusTarget);
  const position = page.getByLabel("Position X", { exact: true });
  const revisedX = 0.25;
  await position.fill(String(revisedX), { timeout: 20_000 });
  await position.press("Enter");
  await position.blur();
  await input.verify(await downloadModel(page, "glb"), undefined, revisedX);

  const buffer = await sharp({ create: { width: 3, height: 2, channels: 4, background: "#c52936" } }).png().toBuffer();
  const file = { name: "replacement.png", mimeType: "image/png", buffer };
  await stale.setFiles(file);
  await page.getByText(/The model changed after the picture picker was opened/).first().waitFor({ timeout: 20_000 });
  await input.verify(await downloadModel(page, "glb"), undefined, revisedX);

  await image.click({ timeout: 20_000 });
  await (await chooseFile(page, "Replace from a file")).setFiles(file);
  const preview = page.getByRole("img", { name: "Stroke base", exact: true }).first();
  const deadline = performance.now() + 20_000;
  do {
    const dimensions = await preview.evaluate(element => {
      if (!(element instanceof HTMLImageElement)) throw new Error("Missing texture image");
      return [element.naturalWidth, element.naturalHeight];
    }, undefined, { timeout: 20_000 });
    if (dimensions[0] === 3 && dimensions[1] === 2) {
      await input.verify(await downloadModel(page, "glb"), buffer, revisedX);
      return;
    }
    await page.evaluate(() => new Promise(requestAnimationFrame));
  } while (performance.now() < deadline);
  throw new Error("The retried picture was not shown in the inspector");
}

async function verifyTexturedStrokes(page: Page) {
  const input = await makeTexturedStrokes();
  const rejection = await rejectPreviewPngOnce(page, input.baseBytes);
  try {
    await (await chooseFile(page)).setFiles({
      name: "textured-strokes.glb", mimeType: "model/gltf-binary", buffer: Buffer.from(input.glb),
    });
    await page.getByText(input.name, { exact: true }).first().waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 2);
    const failed = page.locator('[data-slot="world-surface-status"]:not([data-surface-failed="0"])').first();
    await failed.waitFor({ timeout: 20_000 });
    assert.ok(await rejection.evaluate(probe => probe.rejected()), "The test PNG did not reach the viewport decoder");
    await failed.getByRole("button", { name: "Retry", exact: true }).press("Enter", { timeout: 20_000 });
    await failed.waitFor({ state: "hidden", timeout: 20_000 });
  } finally {
    await rejection.evaluate(probe => probe.restore());
    await rejection.dispose();
  }
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const deadline = performance.now() + 15_000;
  do {
    const pixels = await sharp(await canvas.screenshot({ timeout: 15_000 })).removeAlpha().raw().toBuffer();
    let colored = 0;
    for (let at = 0; at < pixels.length; at += 3) {
      if (pixels[at + 1]! > pixels[at]! + 32 && pixels[at + 2]! > pixels[at]! + 24) colored++;
    }
    if (colored >= 12) {
      await input.verify(await downloadModel(page, "glb"));
      await verifyPictureReplacement(page, input);
      return colored;
    }
  } while (performance.now() < deadline);
  throw new Error("The authored point and line textures did not appear in the viewport");
}

async function verifyVariantPages(page: Page) {
  const input = await makeVariantFixture();
  await (await chooseFile(page)).setFiles({
    name: "variant-pages.glb", mimeType: "model/gltf-binary", buffer: Buffer.from(input.bytes),
  });
  await page.getByText(input.title, { exact: true }).first().waitFor({ timeout: 45_000 });
  await waitForMeshes(page, 1);
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const baseline = await downloadModel(page, "glb");
  await renderedTextureSamples(canvas, "green");
  const picker = page.getByRole("combobox", { name: "Material variant", exact: true });
  if (!await picker.isVisible()) await page.getByText("View", { exact: true }).first().click({ timeout: 20_000 });
  const choose = async (label: string | RegExp) => {
    await picker.click({ timeout: 20_000 });
    await page.getByRole("option", { name: label, exact: true }).click({ timeout: 20_000 });
  };

  await choose(`1. ${input.names[0]}`);
  await renderedTextureSamples(canvas, "green");
  await page.getByText("Next variants", { exact: true }).click({ timeout: 20_000 });
  await choose(`32. ${input.names[31]}`);
  await renderedTextureSamples(canvas, "red");
  const number = page.getByLabel("Variant page (2/3)", { exact: true });
  await number.fill("3", { timeout: 20_000 });
  await number.press("Enter");
  await choose(/^65\. Übergröße Oberfläche/);
  const red = await renderedTextureSamples(canvas, "red");
  await choose("Own materials");
  await renderedTextureSamples(canvas, "green");
  assert.deepEqual(await downloadModel(page, "glb"), baseline);
  return red.size;
}

async function verifyExtendedSkin(page: Page) {
  const input = await makeSkinPagesInput();
  await (await chooseFile(page)).setFiles({
    name: "extended-skin.glb", mimeType: "model/gltf-binary", buffer: Buffer.from(input.bytes),
  });
  await page.getByText(input.marker, { exact: true }).first().waitFor({ timeout: 45_000 });
  await waitForMeshes(page, 1);
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const toolbar = page.getByRole("group", { name: "Animation and cameras", exact: true });
  await toolbar.getByRole("combobox", { name: "Camera", exact: true }).click({ timeout: 20_000 });
  await page.getByRole("option", { name: input.lens, exact: true }).click({ timeout: 20_000 });
  const time = toolbar.getByRole("slider", { name: "Time" });
  await time.press("Home");
  const center = async () => {
    const pixels = await renderedTextureSamples(canvas, "red");
    return [...pixels].reduce((sum, pixel) => sum + (pixel / 3) % 64, 0) / pixels.size;
  };
  const rest = await center();
  await time.press("End");
  const deadline = performance.now() + 15_000;
  do {
    const posed = await center();
    if (posed >= rest + 5) {
      await input.verify(await downloadModel(page, "glb"));
      return { rest, posed, translation: input.translation };
    }
  } while (performance.now() < deadline);
  throw new Error("The authored third joint set did not move the marker");
}

async function verifyRigOwnerAfterOpen(page: Page) {
  const [before, after] = await makeRigOwnerInputs();
  const open = async (input: typeof before) => {
    await (await chooseFile(page)).setFiles({
      name: `${input.spec.name}.glb`, mimeType: "model/gltf-binary", buffer: Buffer.from(input.bytes),
    });
    await page.getByText(input.title, { exact: true }).first().waitFor({ timeout: 45_000 });
  };
  const toolbar = page.getByRole("group", { name: "Animation and cameras", exact: true });
  const camera = toolbar.getByRole("combobox", { name: "Camera", exact: true });
  const time = toolbar.getByRole("slider", { name: "Time" });
  const play = toolbar.getByRole("button", { name: "Play (Space)", exact: true });
  const clips = toolbar.getByRole("combobox", { name: "Animation clip", exact: true });
  await open(before);
  await clips.getByText(`${before.spec.name} (1)`, { exact: true }).waitFor({ timeout: 20_000 });
  await clips.click({ timeout: 20_000 });
  await page.getByRole("option", { name: `${before.spec.name} (2)`, exact: true }).click({ timeout: 20_000 });
  await camera.click({ timeout: 20_000 });
  await page.getByRole("option", { name: before.spec.camera, exact: true }).click({ timeout: 20_000 });
  await time.press("End");
  assert.equal(Number(await time.getAttribute("aria-valuenow")), before.durations[1]);
  await toolbar.getByRole("button", { name: "Previous frame", exact: true }).click();
  assert.ok(Number(await time.getAttribute("aria-valuenow")) > 0);
  await play.click();
  await toolbar.getByRole("button", { name: "Pause (Space)", exact: true }).waitFor({ timeout: 20_000 });

  await open(after);
  await clips.getByText(after.spec.name, { exact: true }).waitFor({ timeout: 20_000 });
  await play.waitFor({ timeout: 20_000 });
  await camera.getByText("Free view", { exact: true }).waitFor({ timeout: 20_000 });
  assert.equal(Number(await time.getAttribute("aria-valuenow")), 0);
}

async function verifySharedCameraProjections(page: Page) {
  const fixture = await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/shared-camera.json")).json() as {
    document: { cameras: { perspective: { yfov: number } }[] };
    views: { cameras: { name: string; translation: [number, number, number] }[] }[];
  };
  const input = Buffer.from(JSON.stringify(fixture.document));
  const report = await validateBytes(input, { format: "gltf" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const chooser = await chooseFile(page);
  await chooser.setFiles({ name: "shared-camera.gltf", mimeType: "model/gltf+json", buffer: input });
  await page.getByText("Asymmetric marker", { exact: true }).first().waitFor({ timeout: 45_000 });
  await waitForMeshes(page, 1);
  const transport = page.getByRole("group", { name: "Animation and cameras", exact: true });
  const control = transport.getByRole("combobox", { name: "Camera", exact: true });
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const select = async (label: string) => {
    await control.click({ timeout: 20_000 });
    await page.getByRole("option", { name: label, exact: true }).click({ timeout: 20_000 });
    await control.getByText(label, { exact: true }).waitFor({ timeout: 20_000 });
  };
  const centerX: number[] = [];
  const yfov = fixture.document.cameras[0]!.perspective.yfov;
  const assertProjection = async ({ name, translation }: { name: string; translation: [number, number, number] }) => {
    await select(name);
    const aspect = await canvas.evaluate(surface => (surface as HTMLCanvasElement).width / (surface as HTMLCanvasElement).height);
    const expected = 0.5 + (((-0.8 + 0.9 + 0.15) / 3) - translation[0]) / (2 * translation[2] * Math.tan(yfov / 2) * aspect);
    const deadline = performance.now() + 15_000;
    do {
      const samples = await renderedTextureSamples(canvas, "green");
      const centroid = [...samples].reduce((sum, offset) => sum + ((offset / 3) % 64 + 0.5) / 64, 0) / samples.size;
      if (Math.abs(centroid - expected) < 0.04) {
        centerX.push(centroid);
        return;
      }
    } while (performance.now() < deadline);
    throw new Error(`The camera ${name} did not project the marker near ${expected}`);
  };
  for (const camera of fixture.views[0]!.cameras) await assertProjection(camera);
  assert.ok(Math.abs(centerX[0]! - centerX[1]!) > 0.07, "Shared camera nodes must provide different viewpoints");
  await select("Free view");
  const authoredBeforePreview = await downloadModel(page, "glb");
  const roles = page.getByRole("group", { name: "Surface role", exact: true });
  const switchRole = async (role: "Viewer" | "Editor") => {
    await roles.getByRole("button", { name: role, exact: true }).click({ timeout: 20_000 });
    await roles.and(page.locator(':not([aria-busy="true"])')).getByRole("button", { name: role, exact: true, pressed: true })
      .waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 1);
  };
  const requireCameras = async (names: string[]) => {
    await control.getByText("Free view", { exact: true }).waitFor({ timeout: 20_000 });
    await control.click({ timeout: 20_000 });
    for (const name of names) await page.getByRole("option", { name, exact: true }).waitFor({ timeout: 20_000 });
    assert.deepEqual(await page.getByRole("option").allTextContents(), names);
    await page.keyboard.press("Escape");
  };
  await switchRole("Viewer");
  await page.getByText("Alternate view", { exact: true }).first().click({ timeout: 20_000 });
  await requireCameras(["Free view", "Alternate viewpoint"]);
  await assertProjection(fixture.views[1]!.cameras[0]!);
  await page.getByText("Show document default scene", { exact: true }).click({ timeout: 20_000 });
  await requireCameras(["Free view", "Near viewpoint", "Offset viewpoint"]);
  await switchRole("Editor");
  assert.deepEqual(await downloadModel(page, "glb"), authoredBeforePreview);

  await assertProjection(fixture.views[0]!.cameras[1]!);
  await page.getByText("Alternate view", { exact: true }).first().click({ timeout: 20_000 });
  await page.getByText("Set as default scene", { exact: true }).click({ timeout: 20_000 });
  await requireCameras(["Free view", "Alternate viewpoint"]);
  await assertProjection(fixture.views[1]!.cameras[0]!);

  const bytes = await downloadModel(page, "glb");
  const source = Buffer.from(bytes);
  const data = JSON.parse(source.subarray(20, 20 + source.readUInt32LE(12)).toString()) as {
    scene: number; scenes: { name: string }[]; cameras: unknown[]; nodes: { camera?: number }[];
  };
  assert.equal(data.cameras.length, 1);
  assert.deepEqual(data.nodes.flatMap(node => node.camera === undefined ? [] : [node.camera]), [0, 0, 0]);
  assert.equal(data.scenes[data.scene]?.name, "Alternate view");

  await page.getByRole("tab", { name: "Source", exact: true }).click({ timeout: 20_000 });
  const sourceHost = page.locator(".semio-text-editor-host:visible").first();
  const sourceEditor = sourceHost.locator('[data-text-editor-ready="true"]').getByRole("textbox");
  await sourceEditor.waitFor({ timeout: 20_000 });
  const draft = JSON.parse(await sourceEditor.inputValue());
  assert.equal(draft.document.cameras[0].type, "perspective");
  assert.deepEqual(draft.document.cameras[0].perspective, fixture.document.cameras[0]!.perspective);
  const renamedCamera = "Shared camera from Source";
  draft.document.cameras[0].name = renamedCamera;
  const dirty = sourceHost.and(page.locator('[data-dirty="true"]'));
  await pasteSourceDraft(sourceEditor, dirty, JSON.stringify(draft, null, 2));
  await sourceHost.getByRole("button", { name: "Apply", exact: true }).click({ timeout: 20_000 });
  await dirty.waitFor({ state: "hidden", timeout: 20_000 });
  await page.getByRole("tab", { name: "Inspector", exact: true }).click({ timeout: 20_000 });
  const cameraExport = JSON.parse(new TextDecoder().decode(await downloadModel(page, "gltf")));
  assert.equal(cameraExport.cameras[0].name, renamedCamera);
  assert.deepEqual(cameraExport.cameras[0].perspective, fixture.document.cameras[0]!.perspective);
  return centerX;
}

async function observeBrowserWork<T>(page: Page, work: () => Promise<T>) {
  const monitor = await page.evaluateHandle(() => {
    let frames = 0;
    let maximumFrameGap = 0;
    let last = performance.now();
    let request = 0;
    let intakeStatus = false;
    let importStatus = false;
    let handoffStatus = false;
    let determinateProgress = false;
    let cancelAvailable = false;
    const sample = (now: number) => {
      frames++;
      maximumFrameGap = Math.max(maximumFrameGap, now - last);
      last = now;
      const bands = document.querySelectorAll('[data-semio-file-intake-band][role="status"], [data-semio-import-band][role="status"], [data-operation-handoff][role="status"]');
      for (const band of bands) {
        if (band.getClientRects().length === 0 || getComputedStyle(band).visibility !== "visible") continue;
        intakeStatus ||= band.hasAttribute("data-semio-file-intake-band");
        importStatus ||= band.hasAttribute("data-semio-import-band");
        handoffStatus ||= band.hasAttribute("data-operation-handoff");
        determinateProgress ||= band.querySelector('progress[value], [role="progressbar"][aria-valuenow]') !== null;
        cancelAvailable ||= [...band.querySelectorAll("button:not(:disabled)")].some(button =>
          /cancel/i.test(button.getAttribute("aria-label") ?? button.textContent ?? ""));
      }
      request = requestAnimationFrame(sample);
    };
    request = requestAnimationFrame(sample);
    return () => {
      cancelAnimationFrame(request);
      const longestFrameGapMs = Math.round(Math.max(maximumFrameGap, performance.now() - last));
      return { frames, longestFrameGapMs, intakeStatus, importStatus, handoffStatus, determinateProgress, cancelAvailable };
    };
  });
  const started = performance.now();
  try {
    const result = await work();
    const browser = await monitor.evaluate(stop => stop());
    return { result, elapsedMs: Math.round(performance.now() - started), browser };
  } catch (error) {
    await monitor.evaluate(stop => stop()).catch(() => undefined);
    throw error;
  } finally {
    await monitor.dispose();
  }
}

async function verifyInlineExportCancellation(page: Page) {
  const selector = "[data-semio-document-export-band]";
  const probe = await page.evaluateHandle((selector) => {
    let sampled: { completed: number; total: number } | null = null;
    const observer = new MutationObserver(() => {
      const row = document.querySelector(selector);
      const bar = row?.querySelector("progress");
      const cancel = row?.querySelector("button");
      if (!bar || !cancel || cancel.getAttribute("aria-disabled") === "true" || bar.value <= 0 || bar.value >= bar.max) return;
      sampled = { completed: bar.value, total: bar.max };
      observer.disconnect();
      cancel.click();
    });
    observer.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["value", "aria-disabled"] });
    return { sample: () => sampled, stop: () => observer.disconnect() };
  }, selector);
  let downloads = 0;
  const onDownload = () => { downloads++; };
  page.on("download", onDownload);
  try {
    await page.getByText("Save as .glb", { exact: true }).click({ timeout: 20_000 });
    await page.locator('[data-notice-code="shell.documentTransfer.export-cancelled"]').first().waitFor({ timeout: 90_000 });
    await page.locator(selector).waitFor({ state: "hidden", timeout: 20_000 });
    const result = await probe.evaluate(observer => observer.sample());
    assert.ok(result && result.completed < result.total);
    assert.equal(downloads, 0);
    return result;
  } finally {
    page.off("download", onDownload);
    await probe.evaluate(observer => observer.stop());
    await probe.dispose();
  }
}

async function verifyMaterialAndLightPreview(page: Page) {
  const file = resolve(gltf, "🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/material-light.gltf");
  await (await chooseFile(page)).setFiles(file);
  await page.getByText("SpotNode", { exact: true }).first().waitFor({ timeout: 45_000 });
  await page.waitForFunction(() => {
    type Material = {
      alphaMode?: string;
      alphaCutoff?: number;
      baseColor?: number[];
      unlit?: boolean;
      textureCoordinates?: Record<string, number>;
      textureTransforms?: Record<string, { offset: number[]; scale: number[]; rotation: number }>;
    };
    const host = document.querySelector(".semio-world-3d-host");
    const rows = JSON.parse(host?.getAttribute("data-meshes-json") ?? "[]") as { id: string; material?: Material }[];
    const unlit = rows.find(row => row.id === "mesh-0-0")?.material;
    const lit = rows.find(row => row.id === "mesh-1-0")?.material;
    const transform = unlit?.textureTransforms?.baseColorTexture;
    return unlit?.unlit === true && unlit.alphaMode === "MASK" && unlit.alphaCutoff === 0.4
      && unlit.textureCoordinates?.baseColorTexture === 1
      && transform?.offset[0] === 0.4375 && transform.offset[1] === 0.125
      && transform?.scale[0] === 0.5 && transform.scale[1] === 0.75
      && transform.rotation === 0.5
      && lit?.unlit !== true && lit?.alphaMode === "BLEND" && lit.baseColor?.[3] === 0.6
      && lit.textureCoordinates?.baseColorTexture === 0;
  }, undefined, { timeout: 20_000 });
  const world = page.locator(".semio-world-3d-host").first();
  const canvas = world.locator("canvas").first();
  const materialPixels = (await renderedTextureSamples(canvas, "green")).size;
  const lighting = page.getByRole("combobox", { name: "Lighting", exact: true });
  if (!await lighting.isVisible()) await page.getByText("View", { exact: true }).first().click({ timeout: 20_000 });
  const previousLighting = (await lighting.innerText()).trim();
  const chooseLighting = async (label: string) => {
    await lighting.click({ timeout: 20_000 });
    await page.getByRole("option", { name: label, exact: true }).click({ timeout: 20_000 });
  };
  await chooseLighting("Lights of the file");
  await page.getByText("SpotNode", { exact: true }).first().click({ timeout: 20_000 });
  await page.getByText("View from: Front", { exact: true }).click({ timeout: 20_000 });
  const intensity = page.getByLabel("Intensity", { exact: true });
  if (!await intensity.isVisible()) await page.getByRole("tab", { name: "Inspector", exact: true }).click({ timeout: 20_000 });
  const initialIntensity = await intensity.inputValue({ timeout: 20_000 });
  assert.equal(Number(initialIntensity), 12);

  const setIntensity = async (value: string) => {
    await intensity.fill(value, { timeout: 20_000 });
    await intensity.press("Enter");
    await intensity.blur();
    await page.evaluate(async () => {
      for (let frame = 0; frame < 4; frame++) await new Promise(requestAnimationFrame);
    });
  };
  const extent = 96;
  const sample = async () => sharp(await canvas.screenshot({ timeout: 5_000 }))
    .resize(extent, extent, { fit: "fill" }).removeAlpha().raw().toBuffer();
  const cameraAttribute = "data-viewport-camera-json";
  await setIntensity("0");
  await renderedTextureSamples(canvas, "green");
  const camera = await world.getAttribute(cameraAttribute);
  assert.ok(camera);
  const dark = await sample();
  await setIntensity("120");
  const deadline = performance.now() + 20_000;
  let response = { litPixels: 0, greenPixels: 0, stableGreenPixels: 0 };
  do {
    const illuminated = await sample();
    assert.equal(await world.getAttribute(cameraAttribute), camera, "Editing a light moved the preview camera");
    response = comparePunctualLightFrames(dark, illuminated, extent);
    if (response.litPixels >= 12 && response.greenPixels >= 24
      && response.stableGreenPixels >= 0.9 * response.greenPixels) break;
  } while (performance.now() < deadline);
  assert.ok(response.litPixels >= 12 && response.greenPixels >= 24
    && response.stableGreenPixels >= 0.9 * response.greenPixels, `The spotlight did not illuminate the lit triangle with a stable unlit control: ${JSON.stringify(response)}`);
  await setIntensity(initialIntensity);
  await chooseLighting(previousLighting);
  console.log(JSON.stringify({ stage: "material-light-preview", ...response }));
  return materialPixels;
}

async function verifyResponsiveWorkbench(page: Page) {
  const desktop = page.viewportSize();
  assert.ok(desktop);
  const baseline = await downloadModel(page, "glb");
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const panel = page.getByRole("button", { name: responsiveLaw.panelAccessibleName, exact: true });
  const sheet = page.locator('[data-panel="mobilePanel"]');
  const resize = async (size: { width: number; height: number }) => {
    await page.setViewportSize(size);
    await page.waitForFunction(({ width, height }) => matchMedia(`(width: ${width}px) and (height: ${height}px)`).matches, size);
    await waitForMeshes(page, responsiveLaw.viewportMeshCount);
  };
  const measure = async (minimumWidthRatio: number) => {
    const pixels = (await renderedTextureSamples(canvas, "green")).size;
    const geometry = await canvas.evaluate(element => {
      const bounds = element.getBoundingClientRect();
      return { width: bounds.width, height: bounds.height, viewportWidth: innerWidth, documentWidth: document.documentElement.scrollWidth };
    });
    assert.ok(geometry.width >= geometry.viewportWidth * minimumWidthRatio && geometry.height > 100, JSON.stringify(geometry));
    assert.ok(geometry.documentWidth <= geometry.viewportWidth + 1, JSON.stringify(geometry));
    return { ...geometry, renderedPixels: pixels };
  };

  await resize(responsiveLaw.phone);
  await panel.waitFor({ state: "visible", timeout: 20_000 });
  if (await sheet.isVisible()) {
    await panel.tap({ timeout: 20_000 });
    await sheet.waitFor({ state: "hidden", timeout: 20_000 });
  }
  await panel.tap({ timeout: 20_000 });
  await sheet.waitFor({ state: "visible", timeout: 20_000 });
  assert.equal(await panel.getAttribute("aria-pressed"), "true");
  assert.ok(await canvas.evaluate(element => element.closest("[inert]") !== null));
  await panel.tap({ timeout: 20_000 });
  await sheet.waitFor({ state: "hidden", timeout: 20_000 });

  await panel.focus();
  await panel.press("Space");
  await sheet.waitFor({ state: "visible", timeout: 20_000 });
  await page.keyboard.press("Escape");
  await sheet.waitFor({ state: "hidden", timeout: 20_000 });
  assert.equal(await panel.getAttribute("aria-pressed"), "false");
  assert.ok(await panel.evaluate(element => document.activeElement === element));
  assert.ok(await canvas.evaluate(element => element.closest("[inert]") === null));

  const phone = await measure(responsiveLaw.phoneMinimumCanvasWidthRatio);
  await resize(responsiveLaw.tablet);
  await panel.waitFor({ state: "hidden", timeout: 20_000 });
  const tablet = await measure(responsiveLaw.tabletMinimumCanvasWidthRatio);
  const { name, interactionId, initialX, updatedX } = responsiveLaw.edit;
  await page.getByText(name, { exact: true }).first().tap({ timeout: 20_000 });
  const positionX = page.getByLabel("Position X", { exact: true });
  if (!await positionX.isVisible()) await page.getByRole("tab", { name: "Inspector", exact: true }).tap({ timeout: 20_000 });
  const waitForX = (x: number) => page.waitForFunction(({ interactionId, x }) => {
    const world = document.querySelector(".semio-world-3d-host");
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as { interactionId: string; matrix: number[] }[];
    return instances.some(instance => instance.interactionId === interactionId && Math.abs(instance.matrix[12]! - x) < 0.0005);
  }, { interactionId, x }, { timeout: 20_000 });
  await waitForX(initialX);
  await positionX.fill(String(updatedX), { timeout: 20_000 });
  await positionX.press("Enter");
  await positionX.blur();
  await waitForX(updatedX);
  await page.keyboard.press("ControlOrMeta+z");
  await waitForX(initialX);
  await resize(desktop);
  assert.deepEqual(await downloadModel(page, "glb"), baseline);
  const result = { phone, tablet };
  console.log(JSON.stringify({ stage: "responsive-workbench", ...result }));
  return result;
}

async function verifyPreviewContextRecovery(page: Page) {
  const world = page.locator(".semio-world-3d-host").first();
  const canvas = world.locator("canvas").first();
  const fault = world.locator('[role="alert"][data-fault-code="gpu.unavailable"]');
  const baseline = await downloadModel(page, "glb");
  await renderedTextureSamples(canvas, "green");
  const loss = await losePreviewContext(canvas);
  try {
    await fault.waitFor({ state: "visible", timeout: 20_000 });
    assert.equal(await loss.evaluate(state => state.isLost()), true);
    assert.deepEqual(await downloadModel(page, "glb"), baseline);
    assert.equal(await loss.evaluate(state => state.restore()), true);
    await fault.waitFor({ state: "hidden", timeout: 20_000 });
    const pixels = (await renderedTextureSamples(canvas, "green")).size;
    assert.deepEqual(await downloadModel(page, "glb"), baseline);
    console.log(JSON.stringify({ stage: "preview-context-restored", renderedPixels: pixels }));
    return pixels;
  } finally {
    await loss.dispose();
  }
}

async function gpuInstancingInput() {
  const fixture = await Bun.file(resolve(gltf, "🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/gpu-instancing.json")).json() as {
    document: Record<string, unknown>;
    sceneOrigins: [number, number, number][];
  };
  return { ...fixture, buffer: Buffer.from(JSON.stringify(fixture.document)) };
}

async function verifyGpuInstancing(page: Page) {
  const input = await gpuInstancingInput();
  await (await chooseFile(page)).setFiles({
    name: "gpu-instancing.gltf",
    mimeType: "model/gltf+json",
    buffer: input.buffer,
  });
  const selectedNode = page.getByText("GPU rack specimens", { exact: true }).first();
  await selectedNode.waitFor({ timeout: 45_000 });
  const waitForPlacements = async (delta: number) => {
    await page.waitForFunction(({ origins, delta }) => {
      const host = document.querySelector(".semio-world-3d-host");
      const rows = JSON.parse(host?.getAttribute("data-instances-json") ?? "[]") as {
        id: string;
        interactionId: string;
        matrix: number[];
      }[];
      return rows.length === origins.length
        && new Set(rows.map(row => row.id)).size === rows.length
        && rows.filter(row => row.interactionId === "node-1").length === 2
        && rows.some(row => row.interactionId === "node-2")
        && rows.every((row, i) => row.matrix.slice(12, 15).every((value, axis) =>
          Math.abs(value - origins[i]![axis]! - (axis === 0 ? delta : 0)) < 0.0005));
    }, { origins: input.sceneOrigins, delta }, { timeout: 20_000 });
  };
  await waitForPlacements(0);
  await selectedNode.click();
  const x = page.getByLabel("Position X", { exact: true });
  await x.fill("1", { timeout: 20_000 });
  await x.press("Enter");
  await x.blur();
  await waitForPlacements(1);
  await page.keyboard.press("ControlOrMeta+z");
  await waitForPlacements(0);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await waitForPlacements(1);
  const copy = Buffer.from(await downloadModel(page, "glb"));
  const validation = await validateBytes(copy, { format: "glb" });
  assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
  const exported = JSON.parse(copy.subarray(20, 20 + copy.readUInt32LE(12)).toString()) as {
    extensionsRequired: string[];
    nodes: { name?: string; translation?: number[]; extensions?: Record<string, { attributes: Record<string, number> }> }[];
  };
  const node = exported.nodes.find(row => row.name === "GPU rack specimens");
  assert.equal(node?.translation?.[0], 1);
  assert.ok(exported.extensionsRequired.includes("EXT_mesh_gpu_instancing"));
  assert.deepEqual(Object.keys(node?.extensions?.EXT_mesh_gpu_instancing?.attributes ?? {}).sort(), ["ROTATION", "SCALE", "TRANSLATION", "_ID"]);
}

async function verifyOpaqueGlbExport(page: Page) {
  const { container, opaque, fixture } = await makeOpaqueGlbInput();
  await (await chooseFile(page)).setFiles({
    name: "opaque.glb", mimeType: "model/gltf-binary", buffer: container,
  });
  const warning = page.getByText("This model includes content from a GLB with unrecognized chunks. Exported copies omit those chunks. Keep the original GLB.", { exact: true }).first();
  await warning.waitFor({ timeout: 45_000 });
  await waitForMeshes(page, 1);
  const surface = await page.locator(".semio-world-3d-host").first().boundingBox();
  assert.ok(surface && surface.height >= 100, "The warning must leave room for the viewport");
  await page.getByText(fixture.title, { exact: true }).first().click({ timeout: 20_000 });
  const position = page.getByLabel("Position X", { exact: true });
  await position.fill("0.25", { timeout: 20_000 });
  await position.press("Enter");
  await position.blur();
  await warning.waitFor({ timeout: 20_000 });
  const downloadEvents: string[] = [];
  const capture = (file: { suggestedFilename(): string }) => downloadEvents.push(file.suggestedFilename());
  page.on("download", capture);
  try {
    await page.getByText("Save as .glb", { exact: true }).click({ timeout: 20_000 });
    await page.getByText(/This model contains GLB data the editor cannot export/).first().waitFor({ timeout: 20_000 });
    assert.deepEqual(downloadEvents, []);
    const copy = Buffer.from(await downloadModel(page, "glb", "Export GLB copy"));
    assert.deepEqual(downloadEvents, ["model.glb"]);
    const validation = await validateBytes(copy, { format: "glb" });
    assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
    assert.ok(!validation.issues.messages.some(issue => issue.code === "GLB_UNKNOWN_CHUNK_TYPE"));
    assert.equal(copy.indexOf(opaque), -1);
    const root = (await new NodeIO().readBinary(copy)).getRoot();
    assert.deepEqual(root.listAnimations().map(clip => clip.getName()), [fixture.spec.name, fixture.spec.name]);
    assert.equal(root.listNodes().find(node => node.getName() === fixture.title)?.getTranslation()[0], 0.25);
    assert.deepEqual(container.subarray(-opaque.length), opaque);
    const textCopy = await downloadModel(page, "gltf", "Export glTF copy");
    assert.deepEqual(downloadEvents, ["model.glb", "model.gltf"]);
    const textValidation = await validateBytes(textCopy, { format: "gltf" });
    assert.equal(textValidation.issues.numErrors, 0, JSON.stringify(textValidation.issues.messages));
    const textDocument = JSON.parse(new TextDecoder().decode(textCopy));
    assert.deepEqual(textDocument.animations.map((clip: { name: string }) => clip.name), [fixture.spec.name, fixture.spec.name]);
    assert.equal(textDocument.nodes.find((node: { name: string }) => node.name === fixture.title)?.translation?.[0], 0.25);
  } finally { page.off("download", capture); }
  await (await chooseFile(page)).setFiles({
    name: "ordinary.glb", mimeType: "model/gltf-binary", buffer: Buffer.from(fixture.bytes),
  });
  await warning.waitFor({ timeout: 45_000, state: "hidden" });
  await downloadModel(page, "glb");
  await (await chooseFile(page, "Import into scene")).setFiles({
    name: "opaque-import.glb", mimeType: "model/gltf-binary", buffer: container,
  });
  await warning.waitFor({ timeout: 45_000 });
  await waitForMeshes(page, 2);
  const added = await new NodeIO().readBinary(await downloadModel(page, "glb", "Export GLB copy"));
  assert.equal(added.getRoot().listAnimations().length, 4);
  await page.keyboard.press("ControlOrMeta+z");
  await warning.waitFor({ timeout: 20_000, state: "hidden" });
  const undone = await new NodeIO().readBinary(await downloadModel(page, "glb"));
  assert.equal(undone.getRoot().listAnimations().length, 2);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await warning.waitFor({ timeout: 20_000 });
  await waitForMeshes(page, 2);
}

async function embeddedPictureInput() {
  const fixture = await Bun.file(resolve(gltf, "👁️viewer/🧩️surface/🖼️thumbnail/🧪️tests/🔬️unit/scene-thumbnail.json")).json() as {
    embedded: { bytes: string; rgba: number[]; headers: { value: string; encoding: "percent" | "base64" }[] };
  };
  const { bytes, rgba, headers } = fixture.embedded;
  const png = Buffer.from(bytes, "base64");
  const percent = Array.from(png, byte => "%" + byte.toString(16).padStart(2, "0")).join("");
  const document = await Bun.file(resolve(naturalFixtures, "triangle.gltf")).json();
  const images = headers.map(({ value, encoding }, index) => ({
    name: `Embedded thumbnail ${index + 1}`,
    uri: value + "," + (encoding === "percent" ? percent : bytes),
  }));
  const marker = "Embedded thumbnail specimen";
  document.nodes[0].name = marker;
  document.images = images;
  return { document, images, marker, png, rgba };
}

async function verifyEmbeddedPictureThumbnails(page: Page) {
  const { document, images, marker, rgba } = await embeddedPictureInput();
  await (await chooseFile(page)).setFiles({
    name: "embedded-pictures.gltf",
    mimeType: "model/gltf+json",
    buffer: Buffer.from(JSON.stringify(document)),
  });
  await page.getByText(marker, { exact: true }).first().waitFor({ timeout: 45_000 });
  await waitForMeshes(page, 1);
  const first = page.getByText(images[0]!.name, { exact: true }).first();
  if (!await first.isVisible()) await page.getByText("Resources", { exact: true }).first().click({ timeout: 20_000 });
  for (const { name } of images) {
    await page.getByText(name, { exact: true }).first().click({ timeout: 20_000 });
    const thumbnail = page.getByRole("img", { name, exact: true }).and(page.locator("img[src^='data:image/png;base64,']")).first();
    const pixel = await thumbnail.evaluate(async element => {
      if (!(element instanceof HTMLImageElement)) throw new Error("Missing embedded thumbnail");
      await element.decode();
      const canvas = window.document.createElement("canvas");
      canvas.width = canvas.height = 1;
      const context = canvas.getContext("2d");
      if (!context) throw new Error("Missing thumbnail pixel context");
      context.drawImage(element, 0, 0);
      return Array.from(context.getImageData(0, 0, 1, 1).data);
    }, undefined, { timeout: 20_000 });
    assert.deepEqual(pixel, rgba, name);
  }
}

async function verifyLargePictureThumbnails(page: Page) {
  for (const input of await makeLargeThumbnailInputs()) {
    await (await chooseFile(page)).setFiles({
      name: `large-picture-${input.format}.glb`, mimeType: "model/gltf-binary", buffer: Buffer.from(input.glb),
    });
    await page.getByText(input.name, { exact: true }).first().waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 1);
    const image = page.getByText(input.imageName, { exact: true }).first();
    if (!await image.isVisible()) await page.getByText("Resources", { exact: true }).first().click({ timeout: 20_000 });
    await image.click({ timeout: 20_000 });
    const thumbnail = page.getByRole("img", { name: input.imageName, exact: true }).and(page.locator("img[src^='blob:']")).first();
    const result = await thumbnail.evaluate(async element => {
      if (!(element instanceof HTMLImageElement)) throw new Error("Missing texture image");
      await element.decode();
      const bytes = await (await fetch(element.currentSrc)).arrayBuffer();
      const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
      return { size: [element.naturalWidth, element.naturalHeight], digest: [...digest] };
    }, undefined, { timeout: 20_000 });
    assert.deepEqual(result, { size: [input.side, input.side], digest: [...createHash("sha256").update(input.bytes).digest()] });
  }
}

async function verifyLargeReopen(browser: Browser, origin: string) {
  const { largeReopenInputs, verifyLargeReopenExport } = await import("./pages-large-fixture.ts");
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, hasTouch: true });
  try {
    const page = await context.newPage();
    const { errors, failedRequests } = observePage(page, origin);
    assert.equal((await page.goto(origin, { waitUntil: "domcontentloaded" }))?.status(), 200);
    await waitForApplication(page, false);
    await dismissPreviewNotice(page);
    const demoReadyMs = await verifyDemo(page);
    const webpTexturePixels = await verifyOptionalWebp(page);
    const cameraProjections = await verifySharedCameraProjections(page);
    const texturedStrokePixels = await verifyTexturedStrokes(page);
    const variantPixels = await verifyVariantPages(page);
  const extendedSkin = await verifyExtendedSkin(page);
    await verifyRigOwnerAfterOpen(page);
    await verifyGpuInstancing(page);
    const materialPreviewPixels = await verifyMaterialAndLightPreview(page);
    await verifyResponsiveWorkbench(page);
    await verifyPreviewContextRecovery(page);
    await verifyOpaqueGlbExport(page);
    await verifyLargePictureThumbnails(page);
    await verifyEmbeddedPictureThumbnails(page);
    const basisu = await basisuSidecarInput(basisuFixture);
    const chooser = await chooseFile(page);
    assert.ok(chooser.isMultiple(), "The glTF document picker must accept its separate resources");
    const filters = (await chooser.element().getAttribute("accept"))?.split(",") ?? [];
    assert.ok(filters.includes(".ktx2"), "The glTF document picker excludes external KTX2 textures");
    const basisuStart = performance.now();
    await chooser.setFiles(basisu.files);
    await page.getByText(basisu.name, { exact: true }).first().waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 1);
    await page.getByText("Resources", { exact: true }).first().click({ timeout: 20_000 });
    await page.getByText(basisu.imageName, { exact: true }).first().click({ timeout: 20_000 });
    const thumbnail = page.getByRole("img", { name: basisu.imageName, exact: true }).first();
    await thumbnail.waitFor({ timeout: 20_000 });
    const preview = await thumbnail.evaluate(async element => {
      if (!(element instanceof HTMLImageElement)) throw new Error("Missing texture image");
      await element.decode();
      const canvas = new OffscreenCanvas(element.naturalWidth, element.naturalHeight);
      const context = canvas.getContext("2d");
      if (!context) throw new Error("Cannot read the texture thumbnail");
      context.drawImage(element, 0, 0);
      return [...context.getImageData(0, 0, 1, 1).data];
    });
    assert.ok(preview[2]! > preview[0]! + 32, "BasisU thumbnail lost the reference grid colour");
    const basisuReadyMs = Math.round(performance.now() - basisuStart);
    await verifyBasisuExport(await downloadModel(page, "glb"), basisu.image);
    const meshopt = await meshoptInput(meshoptFixture);
    await (await chooseFile(page)).setFiles({ name: "meshopt-triangle.gltf", mimeType: "model/gltf+json", buffer: mixedCaseDataUris(meshopt.bytes) });
    await page.getByText(meshopt.name, { exact: true }).first().waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 1);
    await verifyMeshoptOutput(await downloadModel(page, "gltf"), "gltf");
    const meshoptGlb = await downloadModel(page, "glb");
    await verifyMeshoptOutput(meshoptGlb, "glb");
    const optionalMeshopt = await makeMeshoptFallbackInput();
    await (await chooseFile(page)).setFiles({
      name: "meshopt-optional-fallback.gltf", mimeType: "model/gltf+json", buffer: optionalMeshopt.encoded,
    });
    await page.getByText(optionalMeshopt.name, { exact: true }).first().waitFor({ timeout: 45_000 });
    await waitForMeshes(page, 1);
    const meshoptFallbackPixels = (await renderedTextureSamples(page.locator(".semio-world-3d-host canvas").first(), "green")).size;
    const fallbackGlb = await downloadModel(page, "glb");
    await verifyMeshoptFallbackExport(fallbackGlb, optionalMeshopt);
    const cases = [];
    let cancelledReadPercent;
    let supersededReadPercent;
    let cancelledExport: Awaited<ReturnType<typeof verifyInlineExportCancellation>> | undefined;
    const cancelledName = "Cancelled file sentinel";
    const cancelledNode = page.getByText(cancelledName, { exact: true }).first();
    const supersededName = "Superseded file sentinel";
    const supersededNode = page.getByText(supersededName, { exact: true }).first();
    for await (const input of largeReopenInputs()) {
      const fixtureNode = page.getByText(input.name, { exact: true }).first();
      if (cancelledReadPercent === undefined) {
        const cancelledBytes = input.withNodeName(cancelledName);
        await verifyLargeReopenExport(cancelledBytes, cancelledName, input.imageDigest);
        cancelledReadPercent = await verifyDroppedFileReadCancellation(page, cancelledBytes);
        await cancelledNode.waitFor({ state: "hidden", timeout: 20_000 });
        assert.deepEqual(await downloadModel(page, "glb"), fallbackGlb);
      }
      const open = async () => {
        const chooser = await chooseFile(page);
        await chooser.setFiles({ name: `${input.name}.glb`, mimeType: "model/gltf-binary", buffer: input.bytes });
        await fixtureNode.waitFor({ timeout: 90_000 });
      };
      const observeOpen = () => observeBrowserWork(page, open);
      let opening: Awaited<ReturnType<typeof observeOpen>> | undefined;
      if (supersededReadPercent === undefined) {
        const supersededBytes = input.withNodeName(supersededName);
        await verifyLargeReopenExport(supersededBytes, supersededName, input.imageDigest);
        supersededReadPercent = await verifyDroppedFileReadCancellation(page, supersededBytes, async () => { opening = await observeOpen(); });
        assert.equal(await supersededNode.count(), 0);
      } else {
        opening = await observeOpen();
      }
      assert.ok(opening);
      if (cancelledExport === undefined) cancelledExport = await verifyInlineExportCancellation(page);
      const exported = await observeBrowserWork(page, () => downloadModel(page, "glb"));
      await verifyLargeReopenExport(exported.result, input.name, input.imageDigest);
      const reopening = performance.now();
      assert.equal((await page.reload({ waitUntil: "domcontentloaded" }))?.status(), 200);
      await waitForApplication(page, false);
      await fixtureNode.waitFor({ timeout: 90_000 });
      await cancelledNode.waitFor({ state: "hidden", timeout: 20_000 });
      assert.equal(await supersededNode.count(), 0);
      const reopenMs = Math.round(performance.now() - reopening);
      await dismissPreviewNotice(page);
      await verifyLargeReopenExport(await downloadModel(page, "glb"), input.name, input.imageDigest);
      cases.push({
        name: input.name, bytes: input.bytes.length, reopenMs,
        openMs: opening.elapsedMs, openBrowser: opening.browser,
        exportMs: exported.elapsedMs, exportBrowser: exported.browser,
      });
    }
    assert.deepEqual(errors, []);
    assert.deepEqual(failedRequests, []);
    return { demoReadyMs, webpTexturePixels, materialPreviewPixels, cameraProjections, texturedStrokePixels, variantPixels, extendedSkin, meshoptFallbackPixels, basisuReadyMs, cancelledReadPercent, supersededReadPercent, cancelledExport, cases };
  } finally {
    await context.close();
  }
}

function observeServedFiles(
  server: Server, origin: string, filesByPath: ReadonlyMap<string, { bytes: number }>, started = performance.now(),
) {
  const served = { requests: 0, publishedBytes: 0, wasmRequests: 0, wasmPublishedBytes: 0 };
  const wasm: { path: string; startedMs: number; completedMs: number; publishedBytes: number }[] = [];
  server.on("request", (request, response) => {
    if (request.method !== "GET" || !request.url) return;
    let path: string;
    try { path = decodeURIComponent(new URL(request.url, origin).pathname).slice(1) || "index.html"; }
    catch { return; }
    const file = filesByPath.get(path);
    if (!file) return;
    const began = performance.now();
    response.once("finish", () => {
      if (response.statusCode !== 200) return;
      served.requests += 1;
      served.publishedBytes += file.bytes;
      if (/\.wasm(?:\.gz\.bin)?$/u.test(path)) {
        served.wasmRequests += 1;
        served.wasmPublishedBytes += file.bytes;
        wasm.push({
          path, startedMs: Math.round(began - started), completedMs: Math.round(performance.now() - started),
          publishedBytes: file.bytes,
        });
      }
    });
  });
  return () => ({ ...served, wasm: [...wasm] });
}

/** 🧭️ Opens the same Chromium runtime for the release smoke and its standalone probe. */
function launchSmokeBrowser() {
  return chromium.launch({
    headless: true,
    channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
  });
}

async function verifyViewportPicking(browser: Browser, origin: string) {
  const { verifyPackedSurfacePicks } = await import("./pages-surface-picking.ts");
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    const { errors, failedRequests } = observePage(page, origin);
    assert.equal((await page.goto(origin, { waitUntil: "domcontentloaded" }))?.status(), 200);
    await waitForApplication(page, false);
    await dismissPreviewNotice(page);
    const picking = await verifyPackedSurfacePicks(page, () => chooseFile(page), count => waitForMeshes(page, count), work => observeBrowserWork(page, work));
    assert.deepEqual(errors, []);
    assert.deepEqual(failedRequests, []);
    return picking;
  } finally {
    await context.close();
  }
}

async function smoke(folder: string, shellOnly: boolean, filesByPath: ReadonlyMap<string, { bytes: number }>) {
  const { server, origin } = await serveStaticSite(folder);
  let online = true;
  try {
    const browser = await launchSmokeBrowser();
    try {
      const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
      const page = await context.newPage();
      const observed = observePage(page, origin);
      const { errors, failedRequests } = observed;
      await page.addInitScript(() => performance.setResourceTimingBufferSize(2_000));
      const start = performance.now();
      const servedFiles = observeServedFiles(server, origin, filesByPath, start);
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
        console.log(JSON.stringify({ stage: "offline-cache-ready", offlineReadyMs, servedFiles: servedFiles() }));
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
          const viewportPicking = shellOnly ? undefined : await verifyViewportPicking(browser, restored.origin);
          if (viewportPicking) console.log(JSON.stringify({ stage: "viewport-picking", ...viewportPicking }));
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
          .filter(({ path }) => /\.wasm(?:\.gz\.bin)?$/u.test(path));
        return {
          firstContentfulPaintMs: performance.getEntriesByName("first-contentful-paint", "paint")[0]?.startTime ?? null,
          requests: entries.length,
          transferBytes: entries.reduce((bytes, entry) => bytes + entry.transferSize, 0),
          wasm,
        };
      });
      const startupNetwork = await collectNetwork();
      console.log(JSON.stringify({
        stage: "shell-ready", shellOnly, startupMs, startupNetwork, servedFiles: servedFiles(),
        browser: browser.version(), viewport: page.viewportSize(),
        hostLoad: loadavg()[0], hostParallelism: availableParallelism(),
      }));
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
      console.log(JSON.stringify({ stage: "viewport-visible", firstViewportMs, firstViewportNetwork, servedFiles: servedFiles() }));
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
      console.log(JSON.stringify({ stage: "file-opened", openMs }));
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
      await verifySceneAuthoring(page, before.data);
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
      const addPresentationMs = Math.round(performance.now() - addStart);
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
      console.log(JSON.stringify({
        stage: "box-rendered", addMs, addPresentationMs, changedPreviewPixels,
      }));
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
      const animationPreview = await verifyAnimationPreview(page, canvas, transport);
      console.log(JSON.stringify({ stage: "animation-preview", ...animationPreview }));
      const desktop = page.viewportSize()!;
      await verifyTransportGeometry(transport, false);
      await page.setViewportSize({ width: 375, height: 740 });
      try {
        await verifyTransportGeometry(transport, true);
      } finally {
        await page.setViewportSize(desktop);
      }
      const animated = await exportGlb();
      assert.deepEqual(animated.nodes, after.nodes, "Previewing the animation changed the authored node transforms");
      const clips = (await new NodeIO().readBinary(animated.data)).getRoot().listAnimations();
      assert.equal(clips.length, 1);
      const [sampler] = clips[0]!.listSamplers();
      assert.equal(sampler?.getInterpolation(), "LINEAR");
      assert.deepEqual(Array.from(sampler?.getInput()?.getArray() ?? []), [0, 1]);
      const animationValues = (accessor: import("@gltf-transform/core").Accessor | null | undefined) => {
        const values = accessor?.getArray();
        assert.ok(values instanceof Float32Array, "Animation samples must use a float accessor");
        return Array.from(values);
      };
      const translations = animationValues(sampler?.getOutput());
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
      assert.deepEqual(animationValues(tracks[0]!.getSampler()?.getOutput()), translations);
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
          values: animationValues(clip.listSamplers()[0]?.getOutput()),
        }));
      };
      const transforms = await readClips();
      assert.deepEqual(transforms.map(clip => clip.path), ["translation", "rotation", "scale"]);
      const rotations = transforms[1]!.values;
      const expectedRotation = [0, 0, 0, 1, 0, Math.SQRT1_2, 0, Math.SQRT1_2];
      assert.equal(rotations.length, expectedRotation.length);
      assert.ok(rotations.every((value, index) => Math.abs(value - expectedRotation[index]!) < 1e-6));
      assert.deepEqual(transforms[2]?.values, [1, 1, 1, 1.5, 1.5, 1.5]);
      const clipPicker = transport.getByRole("combobox", { name: "Animation clip", exact: true });
      const clipTime = transport.getByRole("slider", { name: "Time", exact: true });
      await clipPicker.click({ timeout: 20_000 });
      await page.getByRole("option", { name: "Scale", exact: true }).click({ timeout: 20_000 });
      await clipTime.press("End", { timeout: 20_000 });
      const lastFrame = await clipTime.getAttribute("aria-valuenow");
      assert.ok(Number(lastFrame) > 0);
      const clipRow = (name: string) => page.getByRole("treeitem").filter({ has: page.getByText(name, { exact: true }) }).last();
      const rotationRow = clipRow("Rotation");
      if (!await rotationRow.isVisible()) await page.getByText("Resources", { exact: true }).first().click({ timeout: 20_000 });
      const deleteAnimation = page.getByText("Delete animation", { exact: true });
      await rotationRow.click({ timeout: 20_000 });
      await deleteAnimation.click({ timeout: 20_000 });
      await deleteAnimation.waitFor({ state: "hidden", timeout: 20_000 });
      assert.deepEqual(await readClips(), [transforms[0], transforms[2]]);
      await clipPicker.getByText("Scale", { exact: true }).waitFor({ timeout: 20_000 });
      assert.equal(await clipTime.getAttribute("aria-valuenow"), lastFrame);

      await clipRow("Scale").click({ timeout: 20_000 });
      await deleteAnimation.click({ timeout: 20_000 });
      await deleteAnimation.waitFor({ state: "hidden", timeout: 20_000 });
      assert.deepEqual(await readClips(), [transforms[0]]);
      assert.equal(Number(await clipTime.getAttribute("aria-valuenow")), 0);
      await verifyMorphAuthoring(page);
      const mixed = await mixedArchiveInput();
      await (await chooseFile(page)).setFiles([
        { name: "unresolved-image.gltf", mimeType: "model/gltf+json", buffer: mixed.missingImageRoot },
        { name: "positions.bin", mimeType: "application/octet-stream", buffer: mixed.positions },
        { name: "resources.zip", mimeType: "application/zip", buffer: mixed.missingImageArchive },
      ]);
      await page.getByText("Unresolved image model", { exact: true }).first().waitFor({ timeout: 20_000 });
      await waitForMeshes(page, 1);
      const findingsTab = page.getByRole("tab", { name: "Findings", exact: true });
      const missingTexture = page.getByText(/^Error: The image cannot be read:/);
      await findingsTab.click({ timeout: 20_000 });
      await missingTexture.waitFor({ timeout: 20_000 });
      await (await chooseFile(page)).setFiles([
        { name: "triangle.gltf", mimeType: "model/gltf+json", buffer: mixed.root },
        { name: "positions.bin", mimeType: "application/octet-stream", buffer: mixed.positions },
        { name: "resources.zip", mimeType: "application/zip", buffer: mixed.archive },
      ]);
      await page.getByText("moved", { exact: true }).first().waitFor({ timeout: 20_000 });
      assert.equal(await page.getByText("Unselected mixed document", { exact: true }).count(), 0);
      await findingsTab.click({ timeout: 20_000 });
      await missingTexture.waitFor({ state: "hidden", timeout: 20_000 });
      await page.getByRole("tab", { name: "Inspector", exact: true }).click({ timeout: 20_000 });
      verifyArchiveContents((await new NodeIO().readBinary((await exportGlb()).data)).getRoot(), mixed.colors, mixed.texture);
      const { archive, positions, colors, vertexAttributes, texture, textureDimensions } = await archiveInput();
      const archiveChooser = await chooseFile(page);
      const archiveOpenStart = performance.now();
      await archiveChooser.setFiles({ name: "triangle.zip", mimeType: "application/zip", buffer: archive });
      await page.getByText("moved", { exact: true }).first().waitFor({ timeout: 20_000 });
      const archiveOpenMs = Math.round(performance.now() - archiveOpenStart);
      const verifyArchiveModel = async () => {
        const exported = await exportGlb();
        assert.equal(exported.meshes, 1);
        assert.deepEqual(exported.nodes.map(node => node.name), ["moved"]);
        verifyArchiveContents((await new NodeIO().readBinary(exported.data)).getRoot(), colors, texture);
        return exported.data;
      };
      const unpacked = await verifyArchiveModel();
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
      await (await chooseFile(page)).setFiles({
        name: "root.glb", mimeType: "model/gltf-binary", buffer: Buffer.from(before.data),
      });
      await page.getByText("root", { exact: true }).first().waitFor({ timeout: 20_000 });
      await page.getByText("moved", { exact: true }).first().waitFor({ state: "hidden", timeout: 20_000 });
      const reopenChooser = await chooseFile(page);
      const jsonReopenStart = performance.now();
      await reopenChooser.setFiles({
        name: "archive-roundtrip.gltf", mimeType: "model/gltf+json", buffer: Buffer.from(jsonBytes),
      });
      await page.getByText("moved", { exact: true }).first().waitFor({ timeout: 20_000 });
      await waitForMeshes(page, 1);
      const jsonReopenMs = Math.round(performance.now() - jsonReopenStart);
      const reopened = await verifyArchiveModel();
      const rejectedInput = page.locator('[data-notice-code="gltf.finding.invalid-document"], [data-notice-code="shell.documentTransfer.import-failed"]').first();
      for (const invalidFile of [
        resolve(naturalFixtures, "invalid.gltf"),
        { name: "requires-later-gltf.gltf", mimeType: "model/gltf+json", buffer: Buffer.from(JSON.stringify({ asset: { version: "2.3", minVersion: "2.1" } })) },
      ]) {
        await (await chooseFile(page)).setFiles(invalidFile);
        await rejectedInput.waitFor({ timeout: 20_000 });
        await rejectedInput.getByRole("button", { name: /^Close:/ }).click();
        await rejectedInput.waitFor({ state: "hidden", timeout: 20_000 });
        assert.deepEqual((await exportGlb()).data, reopened);
      }
      await (await chooseFile(page)).setFiles({ name: "truncated.glb", mimeType: "model/gltf-binary", buffer: await truncatedGlb() });
      await rejectedInput.waitFor({ timeout: 20_000 });
      assert.deepEqual((await exportGlb()).data, reopened);
      const dropOnCanvas = (name: string, type: string, data: Uint8Array) => canvas.evaluate((surface, input) => {
        const bytes = Uint8Array.from(atob(input.base64), value => value.charCodeAt(0));
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(new File([bytes], input.name, { type: input.type }));
        const bounds = surface.getBoundingClientRect();
        const options = { bubbles: true, cancelable: true, dataTransfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
        const windowId = surface.closest('[data-slot="window"]')?.id;
        surface.dispatchEvent(new DragEvent("dragover", options));
        const accepted = !surface.dispatchEvent(new DragEvent("drop", options));
        return { accepted, windowId };
      }, { name, type, base64: Buffer.from(data).toString("base64") });
      const brokenArchive = await invalidZip();
      assert.equal((await dropOnCanvas(brokenArchive.name, "application/zip", brokenArchive.bytes)).accepted, true);
      const rejectedArchive = page.locator('[data-notice-code="gltf.package.invalid-archive"]').first();
      await rejectedArchive.waitFor({ timeout: 20_000 });
      assert.ok((await rejectedArchive.innerText()).includes(brokenArchive.name));
      assert.deepEqual((await exportGlb()).data, reopened);
      const dropStarted = performance.now();
      const target = await dropOnCanvas("root.glb", "model/gltf-binary", before.data);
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
      const addedDrop = await exportGlb();
      assert.equal(addedDrop.nodes.length, dropped.nodes.length + 1);
      assert.equal(addedDrop.meshes, dropped.meshes + 1);
      const sourceStart = performance.now();
      await verifySourceEdit(page, addedDrop.data);
      const sourceJourneyMs = Math.round(performance.now() - sourceStart);
      const editedDrop = await exportGlb();
      assert.deepEqual(editedDrop.nodes, addedDrop.nodes.map(node => node.name === sourceEdit.nodeBefore
        ? { ...node, name: sourceEdit.nodeAfter } : node));
      assert.equal(editedDrop.meshes, addedDrop.meshes);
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
        startupNetwork, firstViewportMs, firstViewportNetwork, openMs, addMs, addPresentationMs, archiveOpenMs, jsonReopenMs, dropGlbMs, sourceJourneyMs, roleSwitchMs,
        changedPreviewPixels, beforeBytes: before.data.byteLength, editedBytes: after.data.byteLength,
        animatedBytes: animated.data.byteLength, archiveBytes: archive.byteLength, unpackedBytes: unpacked.byteLength,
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

if (process.argv[2] === "--check-morph-input") {
  const { fixture, buffer } = await morphArchiveInput();
  await verifyMorphExport(fixture.reference, fixture, fixture.law.samples);
  await verifyMorphExport(fixture.editedReference, fixture, fixture.law.editedSamples);
  await assert.rejects(verifyMorphExport(fixture.reference, fixture, fixture.law.editedSamples));
  await assert.rejects(verifyMorphExport(fixture.bytes, fixture, fixture.law.samples));
  console.log(JSON.stringify({ stage: "morph-input-checked", bytes: fixture.bytes.length, archiveBytes: buffer.length }));
} else if (process.argv[2] === "--check-gpu-instancing-input") {
  const input = await gpuInstancingInput();
  const validation = await validateBytes(input.buffer, { format: "gltf" });
  assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
  console.log(JSON.stringify({ stage: "gpu-instancing-input-checked", placements: input.sceneOrigins.length }));
} else if (process.argv[2] === "--check-embedded-picture-input") {
  const { images, png, rgba } = await embeddedPictureInput();
  for (const { uri } of images) {
    const [header, payload] = uri.split(",", 2);
    assert.ok(header && payload);
    const bytes = /;base64$/i.test(header)
      ? Buffer.from(payload, "base64")
      : Buffer.from(payload.replaceAll("%", ""), "hex");
    assert.deepEqual(bytes, png);
    const pixels = await sharp(bytes).ensureAlpha().raw().toBuffer();
    assert.deepEqual([...pixels], rgba);
  }
  console.log(JSON.stringify({ stage: "embedded-picture-input-checked", images: images.length }));
} else if (process.argv[2] === "--check-rig-owner-input") {
  const inputs = await makeRigOwnerInputs();
  console.log(JSON.stringify({ stage: "rig-owner-input-checked", glbBytes: inputs.map(input => input.bytes.byteLength) }));
} else if (process.argv[2] === "--check-variant-input") {
  const { bytes, names, pages } = await makeVariantFixture();
  console.log(JSON.stringify({ stage: "variant-input-checked", glbBytes: bytes.byteLength, variants: names.length, pages: pages.length }));
} else if (process.argv[2] === "--check-stroke-input") {
  const { glb } = await makeTexturedStrokes();
  console.log(JSON.stringify({ stage: "textured-strokes-input-checked", glbBytes: glb.byteLength }));
} else if (process.argv[2] === "--check-scene-authoring") {
  await checkSceneAuthoringOracle();
} else if (process.argv[2] === "--check-meshopt-input") {
  const meshopt = await meshoptInput(meshoptFixture);
  const mixed = mixedCaseDataUris(meshopt.bytes);
  const mixedBuffers = JSON.parse(mixed.toString("utf8")).buffers as { uri?: string }[];
  const originalBuffers = JSON.parse(new TextDecoder().decode(meshopt.bytes)).buffers as { uri?: string }[];
  assert.deepEqual(mixedBuffers.map(buffer => buffer.uri?.split(",")[1]), originalBuffers.map(buffer => buffer.uri?.split(",")[1]));
  console.log(JSON.stringify({ meshoptBytes: mixed.length }));
} else if (process.argv[2] === "--check-source-input") {
  await checkSourceInput();
} else if (process.argv[2] === "--check-basisu-sidecar-input") {
  const input = await basisuSidecarInput(basisuFixture);
  console.log(JSON.stringify({ stage: "basisu-sidecar-input-checked", sizes: input.files.map(file => file.buffer.length) }));
} else if (process.argv[2] === "--check-basisu-input") {
  const basisu = await basisuInput(basisuFixture);
  console.log(JSON.stringify({ glbBytes: basisu.bytes.length, basisuBytes: basisu.image.length }));
} else if (process.argv[2] === "--check-demo-input") {
  console.log(JSON.stringify({ embeddedTextureDigests: await checkSourceDemo() }));
} else if (process.argv[2] === "--check-archive-input") {
  const mixed = await mixedArchiveInput();
  const mixedEntries = unzipSync(mixed.archive);
  assert.deepEqual(mixedEntries["nested/alternative.gltf"], Uint8Array.from(mixed.distractor));
  const loose = new Map([["positions.bin", mixed.positions]]);
  const requestedMixed = new Set<string>();
  const mixedReport = await validateBytes(mixed.root, {
    format: "gltf",
    externalResourceFunction: async uri => {
      requestedMixed.add(uri);
      const bytes = loose.get(uri) ?? mixedEntries[uri];
      assert.ok(bytes, `Missing mixed resource ${uri}`);
      return bytes;
    },
  });
  assert.equal(mixedReport.issues.numErrors, 0, JSON.stringify(mixedReport.issues.messages));
  assert.deepEqual(requestedMixed, new Set(["positions.bin", "colors.bin", "header.jpg"]));
  assert.deepEqual(mixedEntries["colors.bin"], Uint8Array.from(mixed.vertexAttributes));
  assert.deepEqual(mixedEntries["header.jpg"], Uint8Array.from(mixed.texture));
  const missingEntries = unzipSync(mixed.missingImageArchive);
  const missingRequests = new Set<string>();
  const missingReport = await validateBytes(mixed.missingImageRoot, {
    format: "gltf",
    externalResourceFunction: async uri => {
      missingRequests.add(uri);
      const bytes = loose.get(uri) ?? missingEntries[uri];
      if (!bytes) throw new Error(`Missing fixture sidecar ${uri}`);
      return bytes;
    },
  });
  assert.deepEqual(missingRequests, new Set(["positions.bin", "colors.bin", "header.jpg"]));
  assert.deepEqual(missingReport.issues.messages.filter(message => message.severity === 0).map(message => message.pointer), ["/images/0/uri"]);
  const { manifest, positions, colors, vertexAttributes, texture, archive } = await archiveInput();
  const entries = unzipSync(archive);
  assert.deepEqual(entries["model/triangle.gltf"], manifest);
  const expectedResources = new Map([
    ["model/resources/positions.bin", positions],
    ["model/resources/colors.bin", vertexAttributes],
    ["model/resources/header.jpg", texture],
  ]);
  const requested = new Set<string>();
  const report = await validateBytes(manifest, {
    format: "gltf",
    externalResourceFunction: async uri => {
      const path = decodeURIComponent(new URL(uri, "https://package.invalid/model/triangle.gltf").pathname).slice(1);
      const expected = expectedResources.get(path);
      assert.ok(expected, `Unexpected resource ${path}`);
      assert.deepEqual(entries[path], Uint8Array.from(expected));
      requested.add(path);
      return entries[path]!;
    },
  });
  assert.deepEqual(requested, new Set(expectedResources.keys()));
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const embedded = JSON.parse(new TextDecoder().decode(manifest));
  for (const [index, bytes] of [positions, vertexAttributes].entries()) {
    embedded.buffers[index].uri = `data:application/octet-stream;base64,${bytes.toString("base64")}`;
  }
  embedded.images[0].uri = `data:image/jpeg;base64,${texture.toString("base64")}`;
  const embeddedReport = await validateBytes(Buffer.from(JSON.stringify(embedded)), { format: "gltf" });
  assert.equal(embeddedReport.issues.numErrors, 0, JSON.stringify(embeddedReport.issues.messages));
  const embeddedModel = await new NodeIO().readJSON({ json: embedded, resources: {} });
  verifyArchiveContents(embeddedModel.getRoot(), colors, texture);
  await mkdir(generated, { recursive: true });
  await writeFile(resolve(generated, "triangle.zip"), archive);
  const invalid = await truncatedGlb();
  const malformed = await validateBytes(invalid, { format: "glb" });
  assert.equal(malformed.issues.numErrors, 1, JSON.stringify(malformed.issues.messages));
  assert.ok(malformed.issues.messages.some(issue => issue.code === "BUFFER_BYTE_LENGTH_MISMATCH"));
  await writeFile(resolve(generated, "truncated.glb"), invalid);
  await invalidZip();
} else if (process.argv[2] === "--check-corrupt-input") {
  await corruptGlTfInputs();
} else if (process.argv[2] === "--check-viewport-picking") {
  const folder = resolve(process.argv[3] ?? "../gltf.semio-tech.com");
  const { receiptSha256 } = await verifyPublication(folder, false);
  const { server, origin } = await serveStaticSite(folder);
  try {
    const browser = await launchSmokeBrowser();
    try {
      const picking = await verifyViewportPicking(browser, origin);
      console.log(JSON.stringify({ receiptSha256, ...picking }));
    } finally {
      await browser.close();
    }
  } finally {
    await closeStaticSite(server);
  }
} else if (process.argv[2] === "--check-browser-runtime") {
  const browser = await launchSmokeBrowser();
  try {
    console.log(JSON.stringify({ version: browser.version(), pinned: existsSync(chromium.executablePath()) }));
  } finally {
    await browser.close();
  }
} else if (process.argv[2] === "--check-publication") {
  await verifyPublication(resolve(process.argv[3] ?? "../gltf.semio-tech.com"), process.argv[4] === "--shell-only");
} else {
  const folder = resolve(process.argv[2] ?? "../gltf.semio-tech.com"), shellOnly = process.argv[3] === "--shell-only";
  const { checkout, receiptSha256, filesByPath } = await verifyPublication(folder, shellOnly);
  if (!checkout && !shellOnly) await rm(verified, { force: true });
  await smoke(folder, shellOnly, filesByPath);
  if (!checkout && !shellOnly) {
    await mkdir(generated, { recursive: true });
    await writeFile(verified, `${receiptSha256}\n`);
  }
  console.log(`Verified ${checkout ? "checkout" : "candidate"} with receipt ${receiptSha256}`);
}
