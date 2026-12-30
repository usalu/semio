import assert from "node:assert/strict";
import { photoUploadFixture } from "./pages-photo-upload-sample.mjs";
import fixture from "./pages-photo-preview.json" with { type: "json" };
import { clickObservedPhoto } from "./pages-photo-hit.mjs";
import { dismissIntroduction, verifySavedChange } from "./pages-details.mjs";

const worldSelector = ".semio-world-3d-host[data-viewport-camera-json]";

async function capturePhotoCamera(page, surface, position) {
  const pose = await page.waitForFunction(({ selector, surface, position, tolerance }) => {
    const world = [...document.querySelectorAll(selector)].find(node => node.getAttribute("data-surface-id") === surface);
    if (!world) return false;
    const matches = camera => Array.isArray(camera?.position) && camera.position.length === 3 &&
      Math.hypot(...camera.position.map((value, axis) => value - position[axis])) <= tolerance;
    const published = JSON.parse(world.getAttribute("data-camera-json") ?? "null");
    const applied = JSON.parse(world.getAttribute("data-viewport-camera-json") ?? "null");
    return matches(published) && matches(applied) && Number.isFinite(applied.fov) && applied.fov > 0 ? applied.position : false;
  }, { selector: worldSelector, surface, position, tolerance: fixture.positionTolerance }, { timeout: 15_000 });
  return pose.jsonValue();
}

async function revealPanel(page, name) {
  const panel = page.getByRole("tabpanel", { name, exact: true });
  if (!await panel.isVisible()) await page.getByRole("tab", { name, exact: true }).click({ timeout: 8000 });
  return panel;
}

/** 💬️ Edits and reloads a real photo caption with the editor’s retained text field. */
export async function exercisePhotoCaption(page, labels, signal) {
  const section = fixture.sections[labels.locale];
  const sample = fixture.keyboard;
  const edit = fixture.captionEdit[labels.locale];
  assert.ok(section && edit, "Unknown Sourcing locale");

  const openPhoto = async caption => {
    signal?.throwIfAborted();
    const pool = await revealPanel(page, labels.pool);
    const stock = pool.getByText(sample.stock[labels.locale], { exact: true }).first();
    await stock.waitFor({ timeout: 60_000 });
    await dismissIntroduction(page, edit);
    await stock.click({ timeout: 15_000 });
    const details = await revealPanel(page, "Details");
    const row = details.getByRole("treeitem", { name: caption, exact: true });
    if (!await row.isVisible()) await details.getByText(section, { exact: true }).click({ timeout: 10_000 });
    await row.click({ timeout: 10_000 });
    const field = details.getByRole("textbox", { name: edit.label, exact: true });
    await field.waitFor({ timeout: 10_000 });
    assert.equal(await field.inputValue(), caption);
    return { details, field };
  };
  const writeCaption = ({ details, field }, value) => verifySavedChange(page, async () => {
    await field.fill(value);
    await page.keyboard.press("Tab");
  }, () => details.getByRole("treeitem", { name: value, exact: true, selected: true }).waitFor({ timeout: 12_000 }));

  await writeCaption(await openPhoto(sample.caption), edit.value);
  await page.reload({ waitUntil: "domcontentloaded" });
  await writeCaption(await openPhoto(edit.value), sample.caption);
  return { sample: sample.sample, persisted: edit.value, restored: sample.caption };
}

async function storedPhotoDigest(page, sha256) {
  return page.evaluate(async digest => {
    const database = await new Promise((resolve, reject) => {
      const open = indexedDB.open("semio-media");
      open.onupgradeneeded = () => open.transaction.abort();
      open.onsuccess = () => resolve(open.result);
      open.onerror = () => reject(open.error);
    });
    try {
      const read = (store, key) => new Promise((resolve, reject) => {
        const request = database.transaction(store, "readonly").objectStore(store).get(key);
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const manifest = await read("manifests", digest);
      if (!manifest || manifest.sha256 !== digest || manifest.chunks.length !== 1) return null;
      const blob = await read("chunks", manifest.chunks[0]);
      if (!(blob instanceof Blob) || blob.size !== manifest.byteLength) return null;
      const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", await blob.arrayBuffer()));
      return { sha256: Array.from(hash, byte => byte.toString(16).padStart(2, "0")).join(""), mediaType: manifest.mediaType, byteLength: blob.size };
    } finally { database.close(); }
  }, sha256);
}

/** 📎️ Exercises a device photo going through the real chooser and surviving an editor reload. */
export async function exercisePhotoUpload(page, labels, signal) {
  const section = fixture.sections[labels.locale];
  const sample = fixture.keyboard;
  const terms = fixture.captionEdit[labels.locale];
  const sampleUpload = photoUploadFixture();
  const droppedSample = photoUploadFixture("drop");
  assert.ok(section && terms, "Unknown Sourcing locale");

  const openStock = async (name = sampleUpload.name) => {
    signal?.throwIfAborted();
    const pool = await revealPanel(page, labels.pool);
    const stock = pool.getByText(sample.stock[labels.locale], { exact: true }).first();
    await stock.waitFor({ timeout: 60_000 });
    await dismissIntroduction(page, terms);
    await stock.click({ timeout: 15_000 });
    const details = await revealPanel(page, "Details");
    return { details, photo: details.getByRole("treeitem", { name, exact: true }) };
  };
  const revealPhotoList = async ({ details, photo }) => {
    if (!await photo.isVisible()) {
      const label = details.getByText(section, { exact: true });
      const expanded = await label.evaluate(element => element.closest("[aria-expanded]")?.getAttribute("aria-expanded"));
      if (expanded !== "true") await label.click({ timeout: 10_000 });
    }
  };

  const proveDecodedPhoto = async name => {
    const preview = await revealPanel(page, labels.preview);
    const image = preview.getByRole("img", { name, exact: true });
    await image.waitFor({ timeout: 15_000 });
    const dimensions = await image.evaluate(async element => {
      await element.decode();
      return [element.naturalWidth, element.naturalHeight];
    });
    assert.deepEqual(dimensions, [1, 1], "The selected photo must decode from its stored bytes");
  };

  const initial = await openStock();
  await revealPhotoList(initial);
  assert.equal(await initial.photo.count(), 0, "The attachment must be absent before the chooser opens");
  await verifySavedChange(page, async () => {
    const upload = initial.details.getByRole("button", { name: terms.attach, exact: true });
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), upload.click()]);
    await chooser.setFiles({ name: sampleUpload.name, mimeType: sampleUpload.mediaType, buffer: sampleUpload.bytes });
  }, () => initial.photo.waitFor({ timeout: 15_000 }));

  await page.reload({ waitUntil: "domcontentloaded" });
  const restored = await openStock();
  await revealPhotoList(restored);
  await restored.photo.click({ timeout: 15_000 });
  await proveDecodedPhoto(sampleUpload.name);
  const calibration = fixture.calibration[labels.locale];
  const cameraDetails = await revealPanel(page, "Details");
  const proveCamera = async fov => {
    const preview = await revealPanel(page, labels.preview);
    const world = preview.locator(worldSelector).filter({ visible: true }).first();
    await world.waitFor({ timeout: 15_000 });
    const scene = await world.getAttribute("data-surface-id");
    await page.waitForFunction(({ selector, scene, fov }) => {
      const container = [...document.querySelectorAll(selector)].find(node => node.getAttribute("data-surface-id") === scene);
      const published = JSON.parse(container?.getAttribute("data-camera-json") ?? "null");
      const applied = JSON.parse(container?.getAttribute("data-viewport-camera-json") ?? "null");
      return [published, applied].every(camera =>
        Math.abs(camera?.fov - fov) < 0.01 && Array.isArray(camera.position) &&
        camera.position.length === 3 && camera.position.every(Number.isFinite)) &&
        applied.position.every((value, axis) => value === published.position[axis]);
    }, { selector: worldSelector, scene, fov }, { timeout: 15_000 });
  };
  await verifySavedChange(page, () => cameraDetails.getByRole("button", { name: calibration.add, exact: true }).click(), () => proveCamera(0.75 * 180 / Math.PI));
  await revealPanel(page, "Details");
  const lens = cameraDetails.getByRole("spinbutton", { name: calibration.lens, exact: true });
  const cameraFov = fixture.calibration.editedFieldOfView;
  await verifySavedChange(page, async () => {
    await lens.fill(String(cameraFov));
    await lens.press("Enter");
  }, () => proveCamera(cameraFov));
  await page.reload({ waitUntil: "domcontentloaded" });
  const calibrated = await openStock();
  await revealPhotoList(calibrated);
  await calibrated.photo.click({ timeout: 15_000 });
  await proveCamera(cameraFov);
  await revealPanel(page, "Details");
  await verifySavedChange(page, () => cameraDetails.getByRole("button", { name: calibration.remove, exact: true }).click(), () => proveDecodedPhoto(sampleUpload.name));
  await revealPanel(page, "Details");
  const caption = restored.details.getByRole("textbox", { name: terms.label, exact: true });
  assert.equal(await caption.inputValue({ timeout: 10_000 }), sampleUpload.name);
  const remove = restored.details.getByRole("button", { name: terms.remove, exact: true });
  await verifySavedChange(page, () => remove.click(), () => restored.photo.waitFor({ state: "detached", timeout: 12_000 }));
  await page.locator("body").click({ position: { x: 5, y: 5 } });
  await page.keyboard.press("ControlOrMeta+z");
  await restored.photo.waitFor({ timeout: 12_000 });

  const media = await storedPhotoDigest(page, sampleUpload.sha256);
  assert.deepEqual(media, { sha256: sampleUpload.sha256, mediaType: sampleUpload.mediaType, byteLength: sampleUpload.bytes.length });
  const beforeDrop = await openStock(droppedSample.name);
  await revealPhotoList(beforeDrop);
  assert.equal(await beforeDrop.photo.count(), 0, "The attachment must be absent before dropping the file");
  const target = beforeDrop.details.locator('[data-ui-node-key="sourcing-details-attachment"]');
  await verifySavedChange(page, async () => {
    const dropConsumed = await target.evaluate((element, file) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(file.bytes)], file.name, { type: file.mediaType }));
      element.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, dataTransfer: transfer }));
      return !element.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer: transfer }));
    }, { name: droppedSample.name, mediaType: droppedSample.mediaType, bytes: Array.from(droppedSample.bytes) });
    assert.ok(dropConsumed, "The selected object's attachment controls must consume the drop");
  }, () => beforeDrop.photo.waitFor({ timeout: 15_000 }));
  await page.reload({ waitUntil: "domcontentloaded" });
  const proveDrop = async () => {
    const persistedDrop = await openStock(droppedSample.name);
    await revealPhotoList(persistedDrop);
    await persistedDrop.photo.click({ timeout: 15_000 });
    await proveDecodedPhoto(droppedSample.name);
    const observed = await storedPhotoDigest(page, droppedSample.sha256);
    assert.deepEqual(observed, { sha256: droppedSample.sha256, mediaType: droppedSample.mediaType, byteLength: droppedSample.bytes.length });
    return observed;
  };
  const dropMedia = await proveDrop();
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null, undefined, { timeout: 15_000 });
  const context = page.context();
  await context.setOffline(true);
  try {
    await page.reload({ waitUntil: "domcontentloaded" });
    await proveDrop();
  } finally { await context.setOffline(false); }
  return { name: sampleUpload.name, ...media, persisted: true, decoded: true, cameraReversible: true, cameraFov, restoredAfterDelete: true, drop: { name: droppedSample.name, ...dropMedia, persisted: true, decoded: true, offline: true } };
}

/** 📷️ Exercises both keyboard photo selection and a real hit on a mounted viewer photo plane. */
export async function exercisePhotoPreview(page, labels, signal) {
  const section = fixture.sections[labels.locale];
  assert.ok(section, "Unknown Sourcing locale");
  const reveal = name => revealPanel(page, name);

  await page.getByRole("button", { name: labels.viewer, exact: true }).click({ timeout: 8000 });
  const pool = await reveal(labels.pool);
  await pool.getByRole("button", { name: new RegExp("^" + labels.increase, "u") }).first().waitFor({ state: "detached", timeout: 15_000 });
  const evidence = {};
  for (const [mode, sample] of [["keyboard", fixture.keyboard], ["pointer", fixture.pointer]]) {
    signal?.throwIfAborted();
    await reveal(labels.pool);
    const stock = sample.stock[labels.locale];
    await pool.getByText(stock, { exact: true }).first().click({ timeout: 20_000 });
    const details = await reveal("Details");
    await details.getByText(stock).first().waitFor({ timeout: 10_000 });
    const photo = details.getByRole("treeitem", { name: sample.caption, exact: true });
    if (!await photo.isVisible()) await details.getByText(section, { exact: true }).click({ timeout: 10_000 });
    await photo.waitFor({ timeout: 10_000 });
    assert.notEqual(await photo.getAttribute("aria-selected"), "true", "The sample must start with an unselected photo");

    const preview = await reveal(labels.preview);
    const world = preview.locator(worldSelector).filter({ visible: true }).first();
    const surface = await world.getAttribute("data-surface-id", { timeout: 15_000 });
    assert.ok(surface, "The preview needs a mounted camera surface");
    const previous = JSON.parse(await world.getAttribute("data-camera-json"));
    assert.ok(Array.isArray(previous?.position), "Preview has no initial camera position");
    assert.ok(Math.hypot(...previous.position.map((value, i) => value - sample.position[i])) > fixture.positionTolerance, "Photo verification needs an unselected camera baseline");

    let hit = null;
    if (mode === "keyboard") {
      await reveal("Details");
      await photo.focus({ timeout: 8000 });
      assert.equal(await photo.evaluate(element => element === document.activeElement), true, "The photo is keyboard focusable");
      await page.keyboard.press("Enter");
    } else {
      hit = await clickObservedPhoto(page, world.locator("canvas").filter({ visible: true }).first(), sample.referenceId, signal);
    }
    await reveal("Details");
    await details.getByRole("treeitem", { name: sample.caption, exact: true, selected: true }).waitFor({ timeout: 10_000 });
    await reveal(labels.preview);
    const position = await capturePhotoCamera(page, surface, sample.position);
    evidence[mode] = { sample: sample.sample, position, selected: true, hit };
  }
  return evidence;
}
