/** 🎞️ Verifies the packaged gallery or reopens a reconstruction to exercise its 3D camera controls. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { focusedBrowserCoreV1, focusedFileSha256V1 } from "./🧪️remodel-live-journey/📜️focused-browser-auth.mjs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, output, ...options] = process.argv.slice(2);
const archive = options.find(argument => !argument.startsWith("--"));
const rejectConstraints = options.includes("--reject-constraints");
const solve = options.includes("--solve") || rejectConstraints;
const multiPhotos = options.includes("--multi-photos");
const useWebkit = options.includes("--webkit");
const waitReady = options.includes("--wait-ready");
const coldViewerPreviews = options.includes("--cold-viewer-previews");
const viewerPhotos = options.includes("--viewer-photos") || coldViewerPreviews;
const shortLabel = options.includes("--short-model-label");
const walkGallery = options.includes("--walk-gallery");
const poseMode = options.includes("--pose-mode");
const estimateFromFrames = options.includes("--estimate-from-frames");
const saveFresh = options.includes("--save-fresh-reconstruction");
const galleryPreviews = options.includes("--gallery-previews");
const paginate = options.includes("--paginate-gallery") || poseMode || galleryPreviews;
const mobile = options.includes("--mobile");
const tablet = options.includes("--tablet");
const touch = mobile || tablet;
if (!origin || !output || options.some(argument => argument.startsWith("--") && !["--solve", "--reject-constraints", "--mobile", "--tablet", "--multi-photos", "--webkit", "--wait-ready", "--viewer-photos", "--cold-viewer-previews", "--short-model-label", "--walk-gallery", "--paginate-gallery", "--pose-mode", "--gallery-previews", "--estimate-from-frames", "--save-fresh-reconstruction"].includes(argument)) || ((solve || multiPhotos || viewerPhotos || shortLabel || estimateFromFrames) && !archive) || (saveFresh && (archive || touch || paginate))) throw Error("Usage: shot-workspace.mjs <origin> <ticket output folder> [reconstruction archive] [--solve|--reject-constraints] [--mobile|--tablet] [--multi-photos] [--webkit] [--wait-ready] [--viewer-photos|--cold-viewer-previews] [--short-model-label] [--walk-gallery] [--paginate-gallery] [--pose-mode] [--gallery-previews] [--estimate-from-frames] [--save-fresh-reconstruction]");
const generated = join(ticket, "🗑️generated");
const out = resolve(output);
const outputName = relative(generated, out);
if (!outputName || outputName.startsWith("..") || resolve(generated, outputName) !== out) throw Error("Choose an output folder under ticket generated files");
await mkdir(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit, expect } = await import("@playwright/test");
const browser = useWebkit ? await webkit.launch() : await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const viewport = mobile ? { width: 390, height: 844 } : tablet ? { width: 820, height: 1180 } : { width: 1440, height: 900 };
const page = await browser.newPage({ viewport, locale: "en-US", hasTouch: touch, isMobile: touch, acceptDownloads: true });
const startedAt = performance.now();
const report = { origin, browser: useWebkit ? "webkit" : "chromium", mode: archive ? "reconstructed model" : "sample gallery", viewport, steps: [], errors: [], lifecycle: [], depthKernelResponses: [] };
page.on("pageerror", error => report.errors.push(error.message));
page.on("crash", () => report.lifecycle.push({ event: "page crash", elapsedMs: Math.round(performance.now() - startedAt) }));
page.on("console", message => { if (message.type() === "error") report.errors.push(message.text()); });
page.context().on("response", response => {
  if (new URL(response.url()).pathname.endsWith("/offload.wasm")) report.depthKernelResponses.push(response.status());
});
page.setDefaultTimeout(30_000);

const byId = id => page.locator(`[id=${JSON.stringify(id)}]`);
const frames = byId("framework.window.remodelingFrames");
const model = byId("framework.window.remodelingMain");
const gallery = frames.getByRole("region", { name: "All photos" });
const cards = gallery.getByRole("list").locator("button[title]");
const back = frames.getByRole("button", { name: "All photos", exact: true });
const optionButton = byId("framework.window.remodelingMain.measures.unfold");
const checkbox = layer => page.locator(`[id$="/remodeling-measure-layer-${layer}"]`).filter({ visible: true }).first();
const coordinate = (axis, scope = page) => scope.locator(`input[id$="/remodeling-model.camera-position.${axis}"], [id$="/remodeling-model.camera-position.${axis}"] input`).filter({ visible: true }).first();
const numberInput = coordinate("x");
const candidateInstances = model.locator("[data-instances-json]").first();
const readPublished = input => input.evaluate(node => Number(node.closest('[data-slot="window-measure-number"]').dataset.publishedValue));
const readPublishedX = () => readPublished(numberInput);
const sceneInstances = () => candidateInstances.evaluate(host => JSON.parse(host.getAttribute("data-instances-json")));
const visibleSuffix = suffix => page.locator(`[id$="${suffix}"]`).filter({ visible: true }).first();

async function verifyGalleryPreviews(expectedCount) {
  const sources = () => cards.evaluateAll(nodes => nodes.map(node => node.querySelector("img")?.getAttribute("src") ?? null));
  await expect.poll(async () => (await sources()).filter(source => source?.startsWith("data:image/")).length, { timeout: 90_000 }).toBe(expectedCount);
  const pictures = await sources();
  assert.equal(new Set(pictures).size, expectedCount);
  return pictures;
}

async function saveFreshReconstruction() {
  await selectPhoto(1);
  const cancel = frames.getByRole("button", { name: "Cancel", exact: true });
  await frames.getByRole("button", { name: "Estimate camera positions (reconstruct all photos)", exact: true }).click();
  await expect(cancel).toBeVisible({ timeout: 90_000 });
  await expect(cancel).toBeHidden({ timeout: 1_200_000 });
  await expect(model.locator('[data-instances-json*="remodeling-result"]').first()).toBeVisible({ timeout: 120_000 });
  await expect(page.getByText("Saved in this browser.", { exact: true }).first()).toBeVisible({ timeout: 120_000 });
  const button = page.getByRole("button", { name: "Download backup", exact: true }).first();
  const [backup] = await Promise.all([page.waitForEvent("download", { timeout: 120_000 }), button.click()]);
  assert.equal(await backup.failure(), null);
  const target = join(out, basename(backup.suggestedFilename()));
  await backup.saveAs(target);
  report.archive = target;
  report.archiveSha256 = await focusedFileSha256V1(target);
  report.steps.push("Reconstructed, saved and downloaded the current sample archive");
}

async function verifyFramesEstimate() {
  const original = (await sceneInstances()).find(node => node.id === "remodeling-result");
  assert.ok(original, "The reopened document has a reconstruction to preserve");
  if (touch && !(await gallery.isVisible())) await page.getByText("Frames", { exact: true }).first().tap();
  await selectPhoto(1);
  const estimate = frames.getByRole("button", { name: "Estimate camera positions (reconstruct all photos)", exact: true });
  const cancel = frames.getByRole("button", { name: "Cancel", exact: true });
  await expect(estimate).toBeEnabled();
  await estimate.click();
  await expect(cancel).toBeVisible({ timeout: 90_000 });
  await expect.poll(async () => await estimate.isVisible() && await estimate.isEnabled()).toBe(false);
  await back.click();
  await expect(gallery).toBeVisible();
  await expect(cancel).toBeVisible();
  await cancel.click();
  await expect(cancel).toBeHidden({ timeout: 90_000 });
  await selectPhoto(1);
  await expect(estimate).toBeEnabled({ timeout: 90_000 });
  await estimate.click();
  await expect(cancel).toBeVisible({ timeout: 90_000 });
  await expect.poll(async () => await estimate.isVisible() && await estimate.isEnabled()).toBe(false);
  await cancel.click();
  await expect(cancel).toBeHidden({ timeout: 90_000 });
  await expect(estimate).toBeEnabled({ timeout: 90_000 });
  if (touch && await candidateInstances.count() === 0) {
    const modelTab = page.getByRole("tab", { name: "Model", exact: true }).filter({ visible: true }).first();
    const modelButton = page.getByRole("button", { name: "Model", exact: true }).filter({ visible: true }).first();
    await (await modelTab.isVisible() ? modelTab : modelButton).tap();
  }
  assert.deepEqual((await sceneInstances()).find(node => node.id === original.id), original);
  report.steps.push("Started, cancelled, retried and cancelled camera estimation while retaining the existing reconstruction");
}

async function verifyPoseMode(card) {
  const initialize = frames.getByRole("button", { name: "Set camera position at origin", exact: true });
  const clear = frames.getByRole("button", { name: "Clear camera pose prior", exact: true });
  const estimate = frames.getByRole("button", { name: "Estimate camera positions (reconstruct all photos)", exact: true });
  await card.press("Enter");
  await expect(estimate).toBeVisible();
  await initialize.click();
  await expect(clear).toBeVisible();
  const frameX = coordinate("x", frames);
  if (!(await frameX.isVisible())) await byId("framework.window.remodelingFrames.measures.unfold").click();
  for (const axis of ["x", "y", "z"]) await expect.poll(() => readPublished(coordinate(axis, frames))).toBeCloseTo(0, 6);
  await frameX.fill("0.125");
  await frameX.press("Tab");
  await expect.poll(() => readPublished(frameX)).toBeCloseTo(0.125, 6);
  await clear.click();
  await expect(initialize).toBeVisible();
  await page.keyboard.press("ControlOrMeta+z");
  await expect(clear).toBeVisible();
  await clear.click();
  await expect(initialize).toBeVisible();
  await back.click();
  report.steps.push("Initialized, edited and cleared an unplaced camera directly in Frames, then verified Undo");
}

async function verifyGalleryPagination() {
  const { PNG } = await import("pngjs");
  const pictures = Array.from({ length: 26 }, (_, index) => {
    const png = new PNG({ width: 64, height: 48 });
    for (let offset = 0; offset < png.data.length; offset += 4) {
      png.data[offset] = index * 9;
      png.data[offset + 1] = offset % 233;
      png.data[offset + 2] = 170;
      png.data[offset + 3] = 255;
    }
    const number = String(index + 1).padStart(2, "0");
    return { name: `pagination-${number}.png`, mimeType: "image/png", buffer: PNG.sync.write(png) };
  });
  const intro = page.locator("[data-semio-sample-offer]").getByRole("button", { name: "Close", exact: true });
  if (await intro.isVisible()) await intro.click();
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    page.getByRole("button", { name: "Import photos", exact: true }).first().click(),
  ]);
  await chooser.setFiles(pictures);
  await expect(gallery).toBeVisible({ timeout: 90_000 });
  await expect(cards).toHaveCount(24, { timeout: 60_000 });
  const firstPreviews = galleryPreviews ? await verifyGalleryPreviews(24) : null;
  await frames.getByRole("button", { name: "Next photos", exact: true }).click();
  await expect(cards).toHaveCount(2);
  const last = cards.last();
  if (firstPreviews) {
    const following = await verifyGalleryPreviews(2);
    assert.ok(following.every(source => !firstPreviews.includes(source)));
    report.steps.push("Both gallery pages loaded their own distinct image previews");
  }
  if (poseMode) await verifyPoseMode(last);
  const name = await last.innerText();
  await last.click();
  await expect(gallery).toBeHidden();
  await back.click();
  await expect(cards).toHaveCount(2);
  const chosen = gallery.locator('button[aria-current="true"]');
  await expect(chosen).toHaveText(name);
  const targetName = await cards.first().getAttribute("title");
  assert.ok(targetName, "The quick action must name a different source photo");
  const exclude = gallery.getByRole("button", { name: `Exclude ${targetName}`, exact: true });
  const include = gallery.getByRole("button", { name: `Include ${targetName}`, exact: true });
  await exclude.click();
  await expect(include).toBeVisible();
  await expect(chosen).toHaveText(name);
  await include.click();
  await expect(exclude).toBeVisible();
  await expect(chosen).toHaveText(name);
  report.steps.push("Excluded and included a gallery photo without changing the selected shot");
  await frames.getByRole("button", { name: "Previous photos", exact: true }).click();
  await expect(cards).toHaveCount(24);
  report.steps.push("Imported 26 shots and retained the selected photo on the second gallery page");
}

async function selectPhoto(index) {
  if (!(await gallery.isVisible())) await back.click();
  await expect(cards).toHaveCount(24, { timeout: 45_000 });
  const card = cards.nth(index);
  const name = await card.getAttribute("title");
  assert.ok(name, "Selected gallery card must name its source photo");
  if (touch) await card.tap();
  else await card.press("Enter");
  await expect(gallery).toBeHidden();
  return name;
}

async function verifyFrameSliderKeyboard() {
  await expect(cards).toHaveCount(24, { timeout: 45_000 });
  const names = await cards.allTextContents();
  assert.equal(new Set(names).size, names.length, "photo labels must identify the selected frame");
  await selectPhoto(1);
  const slider = frames.getByRole("slider", { name: "Frame", exact: true });
  if (!(await slider.isVisible())) await byId("framework.window.remodelingFrames.measures.unfold").click();
  await expect(slider).toBeVisible();
  for (const [key, index] of [["Home", 0], ["ArrowRight", 1], ["End", 23], ["ArrowLeft", 22]]) {
    await slider.focus();
    await slider.press(key);
    await expect(slider).toHaveAttribute("aria-valuenow", String(index));
    await expect(slider.locator('xpath=ancestor::*[@data-slot="slider"][1]')).toHaveAttribute("data-published-value", String(index), { timeout: 45_000 });
    await back.click();
    await expect(gallery).toBeVisible();
    await expect(gallery.locator('button[aria-current="true"]')).toHaveText(names[index]);
    if (key !== "ArrowLeft") await selectPhoto(index);
  }
  report.steps.push("Keyboard frame slider reached the first and last imported photos and their adjacent photos");
}

async function openOptions() {
  if (!(await checkbox("cameras").isVisible())) await optionButton.click();
  await expect(checkbox("cameras")).toBeVisible();
}

async function verifyViewerPhotos() {
  await expect(page.locator('[data-semio-browser-documents="saved"]')).toBeVisible({ timeout: 60_000 });
  const viewer = page.getByRole("button", { name: "Viewer", exact: true });
  const viewerStarted = performance.now();
  await viewer.click();
  await expect(viewer).toHaveAttribute("aria-pressed", "true", { timeout: 30_000 });
  const panel = page.getByRole("tabpanel", { name: "Model", exact: true });
  await expect(panel.getByRole("application", { name: "Model view", exact: true })).toBeVisible({ timeout: 30_000 });
  const world = panel.locator("[data-instances-json]").first();
  await expect(world).toBeVisible({ timeout: 120_000 });
  if (coldViewerPreviews) report.coldViewerFirstWorldMs = Math.round(performance.now() - viewerStarted);
  const layer = name => visibleSuffix(`/remodeling-view-layer-${name}`);
  if (!(await layer("cameras").isVisible())) await panel.getByRole("button", { name: /^Window Options/ }).click();
  await expect(layer("photos")).toBeVisible();
  await visibleSuffix("/remodeling-view-camera-next").click();
  for (const [cameras, photos] of [[true, true], [false, true], [false, false], [true, false]]) {
    for (const [name, shown] of [["cameras", cameras], ["photos", photos]]) {
      if ((await layer(name).isChecked()) !== shown) await layer(name).click();
    }
    await expect.poll(() => world.evaluate(host => {
      const nodes = JSON.parse(host.getAttribute("data-instances-json"));
      return { cameras: nodes.some(node => node.meshId?.startsWith("remodeling-frustum-")), photos: nodes.some(node => node.id?.endsWith("#picture")) };
    })).toEqual({ cameras, photos });
  }
  report.steps.push("Four independent camera and photo visibility combinations in Viewer");
  if (coldViewerPreviews) {
    const fixture = JSON.parse(await readFile(join(ticket, "🧪️multi-photo-planes.json"), "utf8"));
    await layer("photos").click();
    await expect.poll(async () => {
      const publication = await world.evaluate((host, instanceSuffix) => {
        const nodes = JSON.parse(host.getAttribute("data-instances-json"));
        const meshes = JSON.parse(host.getAttribute("data-meshes-json") ?? "[]");
        const pictures = nodes.filter(node => node.id?.endsWith(instanceSuffix));
        const texture = pictures.map(picture => meshes.find(mesh => mesh.id === picture.meshId)?.content);
        return {
          pictures: pictures.map(({ id, meshId }) => ({ id, meshId })),
          distinctPayloads: new Set(texture.filter(content => typeof content === "string" && content.length > 0)).size,
        };
      }, fixture.instanceSuffix);
      report.coldViewerPhotoPlanes = publication.pictures;
      report.coldViewerDistinctPayloads = publication.distinctPayloads;
      const count = new Set(publication.pictures.map(plane => plane.id)).size;
      return count >= fixture.minimum && count <= fixture.maximum
        && count === publication.distinctPayloads
        && publication.pictures.every(({ id, meshId }) => meshId === fixture.meshPrefix + id.slice(0, -fixture.instanceSuffix.length));
    }, { timeout: 30_000 }).toBe(true);
    report.steps.push("Several distinct 3D images in a fresh Viewer");
    const { assertFigurePhoto, assertFigureCapture, selectedViewerTexture } = await import("./🧪️viewer-photo-oracle.mjs");
    const samples = join(root, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples");
    const manifest = JSON.parse(await readFile(join(samples, "🔣️.json"), "utf8"));
    const files = manifest.samples.find(sample => sample.id === "figure-photos" && sample.action === "importFrames")?.files;
    assert.equal(files?.length, 24, "the cold oracle requires the controlled figure sample");
    const originals = await Promise.all(files.map(file => readFile(join(samples, "🖼️assets", file.path))));
    const cameraLabel = panel.getByText(/^Camera: .+, frame \d+$/);
    await expect(cameraLabel).toBeVisible({ timeout: 30_000 });
    const witnessed = [];
    for (let i = 0; i < 3; i++) {
      if (i > 0) {
        const previous = await cameraLabel.innerText();
        await visibleSuffix("/remodeling-view-camera-next").click();
        await expect.poll(() => cameraLabel.innerText()).not.toBe(previous);
      }
      const frame = Number((await cameraLabel.innerText()).match(/frame (\d+)$/)[1]);
      let selected;
      await expect.poll(async () => {
        selected = await world.evaluate(selectedViewerTexture);
        return selected?.id === "cam-" + frame + "#picture";
      }, { timeout: 30_000 }).toBe(true);
      const expectedFrame = assertFigureCapture(selected.id, frame);
      const texture = Buffer.from(selected.texture, "base64");
      const result = await assertFigurePhoto(texture, originals, expectedFrame);
      const textureFile = `viewer-frame-${expectedFrame}.png`;
      await writeFile(join(out, textureFile), texture, { flag: "wx" });
      const digest = bytes => createHash("sha256").update(bytes).digest("hex");
      witnessed.push({ camera: selected.id, ...result, textureFile, textureSha256: digest(texture), originalSha256: digest(originals[expectedFrame]) });
    }
    assert.equal(new Set(witnessed.map(item => item.frame)).size, witnessed.length);
    report.coldViewerCapturePixels = witnessed;
    report.steps.push("Selected Viewer camera images match labelled figure originals");

    const nextCamera = panel.getByRole("button", { name: "Next camera", exact: true });
    const previousCamera = panel.getByRole("button", { name: "Previous camera", exact: true });
    for (const control of [nextCamera, previousCamera]) {
      await expect(control).toBeVisible();
      await expect(control).not.toHaveAttribute("aria-pressed", /.+/);
    }
    const beforeNavigation = await cameraLabel.innerText();
    await previousCamera.focus();
    await previousCamera.press("Space");
    await expect(cameraLabel).not.toHaveText(beforeNavigation);
    await nextCamera.focus();
    await nextCamera.press("Enter");
    await expect(cameraLabel).toHaveText(beforeNavigation);
    report.steps.push("Viewer camera navigation uses momentary buttons with keyboard support");

  }
}

function worldPosition(point, instance) {
  const [x, y, z, w] = instance.rotation;
  const rotate = (axis, left, right) => [
    left[1] * right[2] - left[2] * right[1],
    left[2] * right[0] - left[0] * right[2],
    left[0] * right[1] - left[1] * right[0],
  ][axis];
  const q = [x, y, z];
  const scaled = point.map((value, axis) => value * instance.scale[axis]);
  const cross = q.map((_, axis) => 2 * rotate(axis, q, scaled));
  return scaled.map((value, axis) => instance.position[axis] + value + w * cross[axis] + rotate(axis, q, cross));
}

async function verifyFixedPositionRun() {
  await openOptions();
  await checkbox("cameras").check();
  const anchors = [];
  for (const index of [1, 8, 15]) {
    const name = await selectPhoto(index);
    await expect(model.getByText(`Camera: ${name}, frame ${index}`, { exact: true })).toBeVisible();
    await openOptions();
    const original = await Promise.all(["x", "y", "z"].map(axis => readPublished(coordinate(axis))));
    assert.ok(original.every(Number.isFinite));
    const shift = rejectConstraints && index === 8 ? -0.5 : 0.125;
    const shifted = Number((original[0] + shift).toFixed(6));
    await numberInput.fill(String(shifted));
    await numberInput.press("Tab");
    await expect.poll(readPublishedX).toBeCloseTo(shifted, 6);
    const cameraId = `cam-${index}`;
    const visibleBefore = (await sceneInstances()).find(node => node.id === cameraId)?.position;
    anchors.push({ cameraId, original, visibleBefore, position: [shifted, original[1], original[2]] });
  }
  report.anchors = anchors;
  report.steps.push("Set three fixed camera positions");
  const fold = byId("framework.window.remodelingMain.measures.fold");
  if (await fold.isVisible()) await fold.click();
  const create = visibleSuffix("remodeling-run.create");
  if (await create.isVisible()) {
    const fast = visibleSuffix("remodeling-run.preset.fast");
    if (await fast.isVisible()) await fast.click();
    await create.click();
  } else {
    const tool = byId("tool.reconstruction");
    if (!(await tool.isVisible())) await byId("framework.category.tool").click();
    if ((await tool.getAttribute("aria-selected")) !== "true") await tool.click();
    const start = visibleSuffix("toolRunStart");
    if (!(await start.isVisible())) {
      const tab = byId("remodeling.run");
      if (await tab.isVisible()) await tab.click();
      else await page.locator('select[data-slot$="-tab-menu"]:visible').filter({ has: page.locator('option[value="remodeling.run"]') }).first().selectOption("remodeling.run");
    }
    await start.click();
  }
  const pause = visibleSuffix("remodeling-run.pause").or(visibleSuffix("toolRunPause")).first();
  await expect(pause).toBeVisible({ timeout: 120_000 });
  await expect(pause).toBeHidden({ timeout: 480_000 });
  if (rejectConstraints) {
    await expect(page.getByText(/Fixed camera constraints could not be satisfied/).filter({ visible: true }).first()).toBeVisible({ timeout: 120_000 });
    const nodes = await sceneInstances();
    for (const anchor of anchors) assert.deepEqual(nodes.find(node => node.id === anchor.cameraId)?.position, anchor.visibleBefore);
    report.steps.push("Incompatible fixed centres were reported and the existing model stayed in place");
    return;
  }
  const results = async () => {
    const nodes = await sceneInstances();
    const mesh = nodes.find(node => node.id === "remodeling-result");
    if (!mesh) return null;
    return anchors.map(anchor => {
      const instance = nodes.find(node => node.id === anchor.cameraId);
      if (!instance) return null;
      const expected = worldPosition(anchor.position, mesh);
      return { id: anchor.cameraId, position: instance.position, expected, error: Math.max(...instance.position.map((value, axis) => Math.abs(value - expected[axis]))) };
    });
  };
  await expect(page.getByText(/^Finalized ·/).first()).toBeVisible({ timeout: 120_000 });
  report.results = await results();
  report.model = (await sceneInstances()).find(node => node.id === "remodeling-result");
  await expect.poll(async () => {
    report.results = await results();
    return report.results?.every(result => result && result.error < 0.001);
  }, { timeout: 15_000 }).toBe(true);
  report.steps.push("Reconstruction applied all three fixed positions");
}

try {
  report.core = await focusedBrowserCoreV1(browser, origin);
  if (archive) report.inputArchiveSha256 = await focusedFileSha256V1(archive);
  await page.goto(origin);
  if (waitReady) {
    await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120_000 });
    report.steps.push("Waited for completed app startup");
  }
  if (archive) {
    const offer = page.locator("[data-semio-sample-offer]");
    if (await offer.isVisible()) await offer.getByRole("button", { name: "Close", exact: true }).click();
    await byId("ui.menuBar.file").click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.locator('[id$=".importArtifactDocument"]').click()]);
    await chooser.setFiles(archive);
    await expect(model.locator('[data-instances-json*="remodeling-result"]').first()).toBeVisible({ timeout: 120_000 });
    await expect(page.locator("[data-semio-archive-import], [data-semio-browser-document-opening]").filter({ visible: true })).toHaveCount(0, { timeout: 120_000 });
    await expect(page.getByText("Saved in this browser.", { exact: true }).first()).toBeVisible({ timeout: 120_000 });
    report.steps.push("Reopened saved reconstruction");
  } else if (!paginate) {
    await page.getByText("Reconstruct sample photos", { exact: true }).click();
    await expect(page.getByText("24 pictures are ready.", { exact: true }).first()).toBeVisible({ timeout: 120_000 });
  }

  if (saveFresh) {
    await verifyFrameSliderKeyboard();
    await saveFreshReconstruction();
  } else if (paginate) {
    await verifyGalleryPagination();
  } else if (estimateFromFrames) {
    await verifyFramesEstimate();
  } else if (walkGallery) {
    await expect(cards).toHaveCount(24, { timeout: 45_000 });
    const shots = await cards.allTextContents();
    assert.equal(new Set(shots).size, shots.length);
    if (!touch) {
      const [first, second] = await Promise.all([cards.first().boundingBox(), cards.nth(1).boundingBox()]);
      assert.ok(first && second, "The first two photo cards must have real layout boxes");
      const [forward, backward] = Math.abs(first.y - second.y) < 1 ? ["ArrowRight", "ArrowLeft"] : ["ArrowDown", "ArrowUp"];
      await cards.first().focus();
      await page.keyboard.press(forward);
      await expect(cards.nth(1)).toBeFocused();
      await page.keyboard.press(backward);
      await expect(cards.first()).toBeFocused();
      await page.keyboard.press("Space");
      await expect(back).toBeVisible();
      await expect(gallery).toBeHidden();
      await back.click();
      await expect(gallery.locator('button[aria-current="true"]')).toHaveText(shots[0]);
      report.steps.push("Arrow keys moved focus between adjacent photos and Space opened the focused photo");
    }
    for (const [index, shot] of shots.entries()) {
      const card = cards.nth(index);
      const current = await gallery.locator('button[aria-current="true"]').allTextContents();
      await card.hover();
      assert.equal(await card.evaluate(node => node.matches(":hover")), true);
      assert.deepEqual(await gallery.locator('button[aria-current="true"]').allTextContents(), current, "hover alone changed the selected photo");
      await card.click();
      await expect(back).toBeVisible();
      await expect(gallery).toBeHidden();
      const initialize = frames.getByRole("button", { name: "Set camera position at origin", exact: true });
      const coordinateInput = frames.locator('input[id$="/remodeling-model.camera-position.x"], [id$="/remodeling-model.camera-position.x"] input');
      const unfold = byId("framework.window.remodelingFrames.measures.unfold");
      let unfolded = false;
      await expect.poll(async () => {
        if (await initialize.isVisible() || await coordinateInput.filter({ visible: true }).count() > 0) return true;
        if (!unfolded && await unfold.isVisible()) { unfolded = true; await unfold.click(); }
        return false;
      }, { timeout: 45_000 }).toBe(true);
      if (await initialize.isVisible()) await expect(initialize).toBeEnabled();
      else await expect(coordinate("x", frames)).toBeEnabled();
      await back.click();
      await expect(gallery.locator('button[aria-current="true"]')).toHaveText(shot);
    }
    report.steps.push(`Hovered without changing selection, then selected and reopened all ${shots.length} shots`);
    report.steps.push("Every selected shot exposes a camera position edit control");
  } else if (viewerPhotos && !solve && !multiPhotos && !shortLabel) {
    await verifyViewerPhotos();
  } else {
    if (touch && !(await gallery.isVisible())) await page.getByText("Frames", { exact: true }).first().tap();
    const chosen = await selectPhoto(1);
    await back.click();
    await expect(gallery.locator('button[aria-current="true"]')).toHaveAttribute("title", chosen);
    report.steps.push(`${touch ? "Touch" : "Keyboard"} selection and return to the same photo`);

    if (archive) {
      const cameraLabel = await selectPhoto(1);
      await expect(model.getByText(`Camera: ${cameraLabel}, frame 1`, { exact: true })).toBeVisible();
      await openOptions();
      if (shortLabel) {
        const fixture = JSON.parse(await readFile(join(ticket, "🧪️model-camera-labels.json"), "utf8"));
        const label = page.getByText(new RegExp("^" + fixture["en-US"] + "$", "iu")).filter({ visible: true }).first();
        await expect(label).toBeVisible();
        const clipped = await label.evaluate(node => {
          const content = document.createRange();
          content.selectNodeContents(node);
          return content.getBoundingClientRect().width > node.getBoundingClientRect().width + 1;
        });
        assert.equal(clipped, false);
        report.steps.push("Next-run camera position label fits the Model options");
      }

      for (const [cameras, photos] of [[true, true], [false, true], [true, false], [false, false]]) {
        for (const [layer, checked] of [["cameras", cameras], ["photos", photos]]) {
          const control = checkbox(layer);
          if ((await control.isChecked()) !== checked) await control.click();
        }
        await expect.poll(() => candidateInstances.evaluate(host => {
          const nodes = JSON.parse(host.getAttribute("data-instances-json"));
          return { cameras: nodes.some(node => node.meshId?.startsWith("remodeling-frustum-")), photos: nodes.some(node => node.id?.endsWith("#picture")) };
        })).toEqual({ cameras, photos });
      }
      report.steps.push("Four camera and photo visibility combinations");
      if (multiPhotos) {
        const fixture = JSON.parse(await readFile(join(ticket, "🧪️multi-photo-planes.json"), "utf8"));
        await checkbox("photos").check();
        const photoNodes = async () => (await sceneInstances()).filter(node => node.id?.endsWith(fixture.instanceSuffix));
        await expect.poll(async () => (await photoNodes()).length).toBeGreaterThanOrEqual(fixture.minimum);
        const nodes = await photoNodes();
        assert.ok(nodes.length <= fixture.maximum);
        assert.equal(new Set(nodes.map(node => node.id)).size, nodes.length);
        assert.equal(new Set(nodes.map(node => node.meshId)).size, nodes.length);
        assert.ok(nodes.every(node => node.meshId === fixture.meshPrefix + node.id.slice(0, -fixture.instanceSuffix.length)));
        const meshes = await candidateInstances.evaluate(host => JSON.parse(host.getAttribute("data-meshes-json")));
        const photoMeshes = nodes.map(node => meshes.find(mesh => mesh.id === node.meshId));
        assert.ok(photoMeshes.every(mesh => typeof mesh?.content === "string" && mesh.content.length > 0));
        assert.equal(new Set(photoMeshes.map(mesh => mesh.content)).size, photoMeshes.length);
        await model.screenshot({ path: join(out, "photo-planes.png") });
        const selected = nodes.find(node => node.selected);
        assert.ok(selected, "The selected Frames photo has its own plane");
        const through = visibleSuffix("/remodeling-measure-camera-view");
        await through.click();
        await expect.poll(async () => (await photoNodes()).map(node => node.id)).not.toContain(selected.id);
        assert.ok((await photoNodes()).length > 0, "Other photos remain visible in camera view");
        await through.click();
        await expect.poll(async () => (await photoNodes()).map(node => node.id)).toContain(selected.id);
        report.photoPlanes = nodes.map(node => node.id);
        await checkbox("photos").uncheck();
        report.steps.push("Multiple independently identified photo planes with camera outlines hidden");
      }

      await openOptions();
      await expect(numberInput).toBeVisible();
      const original = await readPublishedX();
      assert.ok(Number.isFinite(original));
      const edited = Number((original + 0.125).toFixed(6));
      await numberInput.fill(String(edited));
      await numberInput.press("Tab");
      await expect.poll(readPublishedX).toBeCloseTo(edited, 6);
      await selectPhoto(8);
      await selectPhoto(1);
      await openOptions();
      await expect.poll(readPublishedX).toBeCloseTo(edited, 6);
      await page.keyboard.press("ControlOrMeta+z");
      await expect.poll(readPublishedX).toBeCloseTo(original, 6);
      report.steps.push("Published camera position, retained selection and Undo");
      if (solve) await verifyFixedPositionRun();
    }
    if (viewerPhotos) await verifyViewerPhotos();
  }
  assert.deepEqual(report.errors, []);
  console.log(report.steps.join("\n"));
} catch (error) {
  report.failure = error.message;
  await page.screenshot({ path: join(out, "failure.png") }).catch(() => {});
  throw error;
} finally {
  report.elapsedSeconds = Number(((performance.now() - startedAt) / 1000).toFixed(2));
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}
