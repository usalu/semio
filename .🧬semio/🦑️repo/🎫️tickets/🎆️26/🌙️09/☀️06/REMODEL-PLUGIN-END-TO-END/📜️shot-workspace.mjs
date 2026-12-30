/** 🎞️ Verifies the packaged gallery or reopens a reconstruction to exercise its 3D camera controls. */
import assert from "node:assert/strict";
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
const cards = gallery.getByRole("list").getByRole("button");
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
  await cancel.click();
  await expect(cancel).toBeHidden({ timeout: 90_000 });
  await expect(estimate).toBeEnabled({ timeout: 90_000 });
  if (touch && await candidateInstances.count() === 0) {
    const modelTab = page.getByRole("tab", { name: "Model", exact: true }).filter({ visible: true }).first();
    const modelButton = page.getByRole("button", { name: "Model", exact: true }).filter({ visible: true }).first();
    await (await modelTab.isVisible() ? modelTab : modelButton).tap();
  }
  assert.deepEqual((await sceneInstances()).find(node => node.id === original.id), original);
  report.steps.push("Started and cancelled estimation from Frames while retaining the existing reconstruction");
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
  await expect(gallery.locator('button[aria-current="true"]')).toHaveText(name);
  await frames.getByRole("button", { name: "Previous photos", exact: true }).click();
  await expect(cards).toHaveCount(24);
  report.steps.push("Imported 26 shots and retained the selected photo on the second gallery page");
}

async function selectPhoto(index) {
  if (!(await gallery.isVisible())) await back.click();
  await expect(cards).toHaveCount(24, { timeout: 45_000 });
  const card = cards.nth(index);
  const name = await card.innerText();
  if (touch) await card.tap();
  else await card.press("Enter");
  await expect(gallery).toBeHidden();
  return name;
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
        return !!selected;
      }, { timeout: 30_000 }).toBe(true);
      const expectedFrame = assertFigureCapture(selected.id, frame);
      const result = await assertFigurePhoto(Buffer.from(selected.texture, "base64"), originals, expectedFrame);
      witnessed.push({ camera: selected.id, ...result });
    }
    assert.equal(new Set(witnessed.map(item => item.frame)).size, witnessed.length);
    report.coldViewerCapturePixels = witnessed;
    report.steps.push("Selected Viewer camera images match labelled figure originals");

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
    await saveFreshReconstruction();
  } else if (paginate) {
    await verifyGalleryPagination();
  } else if (estimateFromFrames) {
    await verifyFramesEstimate();
  } else if (walkGallery) {
    await expect(cards).toHaveCount(24, { timeout: 45_000 });
    const shots = await cards.allTextContents();
    assert.equal(new Set(shots).size, shots.length);
    for (const [index, shot] of shots.entries()) {
      const card = cards.nth(index);
      await card.hover();
      assert.equal(await card.evaluate(node => node.matches(":hover")), true);
      await card.click();
      await expect(back).toBeVisible();
      await expect(gallery).toBeHidden();
      await back.click();
      await expect(gallery.locator('button[aria-current="true"]')).toHaveText(shot);
    }
    report.steps.push(`Hovered, selected and reopened all ${shots.length} shots`);
  } else if (viewerPhotos && !solve && !multiPhotos && !shortLabel) {
    await verifyViewerPhotos();
  } else {
    if (touch && !(await gallery.isVisible())) await page.getByText("Frames", { exact: true }).first().tap();
    const chosen = await selectPhoto(1);
    await back.click();
    await expect(gallery.locator('button[aria-current="true"]')).toHaveText(chosen);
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
