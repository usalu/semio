import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream, existsSync } from "node:fs";
import { mkdir, mkdtemp, rm, stat, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { NodeIO } from "@gltf-transform/core";
import { zipSync } from "fflate";
import { validateBytes } from "gltf-validator";
import { chromium, type Browser, type Page } from "playwright";
import deepLink from "./pages-deep-link.json" with { type: "json" };
import { fixtureGlb } from "./glb-fixture.mjs";
import type { StaticSiteReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";

const siteModule = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site");
const host = resolve(siteModule, "🗄️host/🟦️.ts");
const { closeStaticSite, serveStaticSite } = await import(host);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const verified = resolve(generated, "verified-pages.json");
const gltf = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any");
const naturalFixtures = resolve(gltf, "✏️editor/🧪️tests/🧫️fixtures/📂️natural");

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

async function verifyInstalled(checkout: string) {
  const receipt: StaticSiteReceipt = await Bun.file(resolve(checkout, ".static-site.json")).json();
  const expected: StaticSiteReceipt = await Bun.file(verified).json();
  assert.equal(receipt.version, expected.version);
  assert.equal(receipt.host, expected.host);
  assert.equal(receipt.release, expected.release);
  const installed = new Map(receipt.files.map(file => [file.path, file]));
  assert.equal(installed.size, receipt.files.length);
  for (const file of expected.files) assert.deepEqual(installed.get(file.path), file);
  for (const file of receipt.files) {
    const path = resolve(checkout, file.path);
    const withinCheckout = relative(checkout, path).replaceAll("\\", "/");
    assert.ok(withinCheckout.length && !withinCheckout.split("/").includes(".."));
    assert.equal(withinCheckout, file.path);
    assert.equal((await stat(path)).size, file.bytes, file.path);
    const digest = createHash("sha256");
    for await (const chunk of createReadStream(path)) digest.update(chunk);
    assert.equal(digest.digest("hex"), file.sha256, file.path);
  }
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

async function verifyDeepLink(browser: Browser, origin: string) {
  const route = new URL(deepLink.path + deepLink.query + deepLink.fragment, origin);
  const page = await browser.newPage({ locale: deepLink.locale });
  try {
    const { errors, failedRequests } = observePage(page, origin, route);
    const start = performance.now();
    const response = await page.goto(route.href, { waitUntil: "domcontentloaded" });
    assert.equal(response?.status(), 404);
    await page.locator("[data-semio-os-ready]").waitFor({ state: "attached", timeout: 95_000 });
    await page.locator(".semio-world-3d-host canvas").first().waitFor({ state: "visible", timeout: 20_000 });
    await page.getByRole("button", { name: deepLink.openFiles, exact: true }).waitFor({ timeout: 20_000 });
    assert.equal(page.url(), route.href);
    assert.deepEqual(errors, []);
    assert.deepEqual(failedRequests, []);
    return Math.round(performance.now() - start);
  } finally {
    await page.close();
  }
}

async function smoke(checkout: string) {
  assert.ok(existsSync(resolve(checkout, "index.html")), `No Pages index in ${checkout}`);
  const { release } = await Bun.file(resolve(checkout, "semio-site.json")).json();
  assert.match(release, /^[0-9a-f]{12}$/);
  const { server, origin } = await serveStaticSite(checkout);
  try {
    const browser = await chromium.launch({
      headless: true,
      channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
    });
    try {
      const page = await browser.newPage({ locale: "en-US", acceptDownloads: true });
      const { errors, failedRequests } = observePage(page, origin);
      await page.addInitScript(() => performance.setResourceTimingBufferSize(2_000));
      const start = performance.now();
      const response = await page.goto(origin, { waitUntil: "domcontentloaded" });
      assert.equal(response?.status(), 200);
      try {
        await page.locator("[data-semio-os-ready]").waitFor({ state: "attached", timeout: 95_000 });
      } catch (error) {
        throw new Error(JSON.stringify({
          text: (await page.locator("body").innerText()).slice(0, 3000),
          errors,
          failedRequests,
        }), { cause: error });
      }
      const startupMs = Math.round(performance.now() - start);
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
      const viewport = page.locator(".semio-world-3d-host").first();
      const canvas = viewport.locator("canvas").first();
      await canvas.waitFor({ state: "visible", timeout: 20_000 });
      const firstViewportMs = Math.round(performance.now() - start);
      const firstViewportNetwork = await collectNetwork();
      const chooseFile = async () => {
        const [chooser] = await Promise.all([
          page.waitForEvent("filechooser", { timeout: 20_000 }),
          page.getByText("Open files", { exact: true }).click({ timeout: 20_000 }),
        ]);
        return chooser;
      };
      const chooser = await chooseFile();
      const openStart = performance.now();
      const naturalInput = await Bun.file(resolve(naturalFixtures, "sample.gltf")).arrayBuffer();
      await chooser.setFiles({
        name: "sample.gltf",
        mimeType: "model/gltf+json",
        buffer: Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from(naturalInput)]),
      });
      await page.getByText("root", { exact: true }).first().waitFor({ timeout: 20_000 });
      const openMs = Math.round(performance.now() - openStart);
      const downloadModel = async (format: "glb" | "gltf") => {
        const [file] = await Promise.all([
          page.waitForEvent("download", { timeout: 20_000 }),
          page.getByText(`Save as .${format}`, { exact: true }).click({ timeout: 20_000 }),
        ]);
        assert.equal(file.suggestedFilename(), `model.${format}`);
        return new Uint8Array(await Bun.file(await file.path()).arrayBuffer());
      };
      const exportGlb = async () => {
        const bytes = await downloadModel("glb");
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
      const archiveChooser = await chooseFile();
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
      const jsonBytes = await downloadModel("gltf");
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
      await (await chooseFile()).setFiles(resolve(naturalFixtures, "invalid.gltf"));
      await rejectedInput.waitFor({ timeout: 20_000 });
      await rejectedInput.getByRole("button", { name: /^Close:/ }).click();
      await rejectedInput.waitFor({ state: "hidden", timeout: 20_000 });
      assert.deepEqual((await exportGlb()).data, unpacked.data);
      await (await chooseFile()).setFiles({ name: "truncated.glb", mimeType: "model/gltf-binary", buffer: await truncatedGlb() });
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
      assert.deepEqual(errors, []);
      assert.deepEqual(failedRequests, []);
      await page.close();
      const deepLinkMs = await verifyDeepLink(browser, origin);
      console.log(JSON.stringify({ release, startupMs, startupNetwork, firstViewportMs, firstViewportNetwork, deepLinkMs, openMs, addMs, archiveOpenMs, dropGlbMs, changedPreviewPixels, beforeBytes: before.data.byteLength, editedBytes: after.data.byteLength, animatedBytes: animated.data.byteLength, archiveBytes: archive.byteLength, unpackedBytes: unpacked.data.byteLength, translations }));
    } finally {
      await browser.close();
    }
  } finally {
    await closeStaticSite(server);
  }
}

if (process.argv[2] === "--check-archive-input") {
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
} else if (process.argv[2] === "--built") {
  const distribution = process.argv[3];
  assert.ok(distribution, "Pass the browser distribution after --built");
  const site = (await Bun.file(resolve(siteModule, "🎛️sites/🔣️.json")).json()).gltf;
  const { verifyStaticSiteInputs } = await import(resolve(siteModule, "🎛️sites/🟦️.ts"));
  const { packStaticSite } = await import(resolve(siteModule, "📦️pack/🟦️.ts"));
  const { publishStaticSite } = await import(resolve(siteModule, "🟦️.ts"));
  const source = resolve(distribution);
  await mkdir(generated, { recursive: true });
  await rm(verified, { force: true });
  await verifyStaticSiteInputs(source, site.requiredFiles, undefined, site.requiredApps);
  const preview = await mkdtemp(resolve(generated, "p-"));
  try {
    const out = resolve(preview, "build");
    await packStaticSite({
      source,
      out,
      documentStorage: site.documentStorage,
      startupRoots: site.startupRoots,
      onDemandRoots: site.onDemandRoots,
      versioned: site.versioned,
      notices: site.packages && { license: resolve("LICENSE.md"), modules: resolve("node_modules"), packages: site.packages },
    });
    const target = resolve(preview, "site");
    await mkdir(resolve(target, ".git"), { recursive: true });
    await writeFile(resolve(target, "CNAME"), `${site.host}\n`);
    const receipt = await publishStaticSite({
      source: out,
      target,
      site,
      image: new Uint8Array(await Bun.file(resolve(site.image)).arrayBuffer()),
      forbiddenWords: [userInfo().username],
    });
    await smoke(target);
    await writeFile(verified, `${JSON.stringify(receipt, null, 2)}\n`);
  } finally {
    await rm(preview, { recursive: true, force: true });
  }
} else {
  const checkout = resolve(process.argv[2] ?? "../gltf.semio-tech.com");
  await verifyInstalled(checkout);
  await smoke(checkout);
}
