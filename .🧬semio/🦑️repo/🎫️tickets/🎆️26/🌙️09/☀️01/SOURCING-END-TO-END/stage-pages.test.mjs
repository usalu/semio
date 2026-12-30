import assert from "node:assert/strict";
import lodash from "lodash";
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, readdir, rm, rmdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { captureRelease, productionCatalogue as catalogue, stage } from "./stage-pages.mjs";

import fixture from "./pages-catalogue-gate.json" with { type: "json" };
import sliderSchema from "./pages-slider-history.schema.json" with { type: "json" };
import photo from "./pages-photo-preview.json" with { type: "json" };
import restock from "./pages-restock-release-gate.json" with { type: "json" };
import { photoUploadFixture } from "./pages-photo-upload-sample.mjs";
import { placementFixture } from "./pages-placement-sample.mjs";

const metadata = [".git", "CNAME", "README.md"];

async function checkout(path) {
  await mkdir(join(path, ".git"), { recursive: true });
  await writeFile(join(path, ".git", "HEAD"), "ref: refs/heads/main\n");
  await writeFile(join(path, "CNAME"), "sourcing.semio-tech.com\n");
  await writeFile(join(path, "README.md"), "# Pages\n");
}

async function assertOriginal(path) {
  assert.deepEqual([...await readdir(path)].sort(), metadata);
  assert.equal(await readFile(join(path, ".git", "HEAD"), "utf8"), "ref: refs/heads/main\n");
  assert.equal(await readFile(join(path, "CNAME"), "utf8"), "sourcing.semio-tech.com\n");
  assert.equal(await readFile(join(path, "README.md"), "utf8"), "# Pages\n");
}

/** 🧪️ Exercise exact staging, stale receipts, collisions and rollback in an isolated checkout. */
export async function testStaging() {
  const slider = fixture.desktop.sliderHistory;
  const validateSlider = new Ajv().compile(sliderSchema);
  assert.ok(validateSlider(slider), JSON.stringify(validateSlider.errors));
  assert.ok(lodash.isEqual(slider.before, slider.undone));
  assert.ok(lodash.isEqual(slider.after, slider.redone));
  assert.notEqual(slider.preview.dimensions, slider.before.dimensions);
  assert.notEqual(slider.preview.readout, slider.before.readout);
  assert.notEqual(slider.after.value, slider.before.value);
  assert.notEqual(slider.after.dimensions, slider.before.dimensions);
  assert.equal(validateSlider({ ...slider, before: { ...slider.before, value: "" } }), false);
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const scratch = await mkdtemp(join(generated, "stage-"));
  try {
    const source = join(scratch, "release");
    const destination = join(scratch, "pages");
    const receiptPath = join(scratch, "receipt.json");
    await mkdir(join(source, "assets"), { recursive: true });
    const data = {
      "index.html": "<title>Sourcing</title>",
      "404.html": "<title>Sourcing</title>",
      ".nojekyll": "",
      "assets/pool.js": "export const pool = []",
    };
    for (const [file, text] of Object.entries(data)) await writeFile(join(source, file), text);
    const artifactPath = join(source, ".semio-artifact.json");
    const manifest = { version: 1, owner: "os-dev:sourcing:react", files: Object.keys(data) };
    await writeFile(artifactPath, JSON.stringify(manifest));
    const profiles = ["en-US", "de-DE"].map(locale => ({
      locale, firstRowMilliseconds: 1, curationMilliseconds: 1, previewMilliseconds: 1,
      warmReloadMilliseconds: 1, offlineReloadMilliseconds: 1,
    }));
    const release = await captureRelease(source);
    const gpuUnavailable = profiles.map(({ locale }) => ({ locale, curationWithoutWebGLVerified: true }));
    const viewerCopyRole = profiles.map(({ locale }) => ({ locale, emptySelectionFault: "clipboard.copy.empty-selection", viewerPressed: true, editorPressedAfterFirstClick: true }));
    const restockExample = restock.profiles.map(({ locale }) => ({ locale, ...restock.evidence }));
    const receipt = { ...release, browserVerified: true, catalogue, desktop: profiles, mobile: profiles, tablet: profiles, gpuUnavailable, viewerCopyRole, restockExample };
    await writeFile(receiptPath, JSON.stringify(receipt));
    await checkout(destination);

    await assert.rejects(stage(source, destination, receiptPath), /native Pages site/u);
    await assertOriginal(destination);

    await rm(artifactPath);
    const site = "0123456789abcdef";
    data["index.html"] = `<link rel="canonical" href="https://sourcing.semio-tech.com/"><meta name="semio-site" content="${site}">`;
    data["service-worker.js"] = "self.addEventListener('fetch', () => {})";
    const nativeFiles = [];
    for (const [path, text] of Object.entries(data)) {
      await writeFile(join(source, path), text);
      nativeFiles.push({ path, bytes: Buffer.byteLength(text), sha256: createHash("sha256").update(text).digest("hex") });
    }
    const nativeManifest = { version: 1, site, bytes: nativeFiles.reduce((sum, file) => sum + file.bytes, 0), files: nativeFiles };
    await writeFile(join(source, "semio-site.json"), JSON.stringify(nativeManifest));
    const native = await captureRelease(source);
    const nativeDestination = join(scratch, "native-pages");
    await checkout(nativeDestination);
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Offline reload/u);
    await assertOriginal(nativeDestination);
    const noOrbit = profiles.map(result => ({ ...result, offlineVerified: true }));
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: noOrbit, mobile: noOrbit, tablet: noOrbit }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /A painted preview/u);
    await assertOriginal(nativeDestination);
    const onlineRaster = { width: 120, height: 90, colors: 5, sha256: "ab".repeat(32) };
    const offline = noOrbit.map(result => ({
      ...result, previewRaster: onlineRaster, previewOrbitDistance: 1.5, offlinePreviewRaster: { ...onlineRaster, sha256: "cd".repeat(32) }, offlinePreviewMilliseconds: 12,
      phoneTabs: { namedTabs: 4, minimumTargetPixels: 44, shownInView: true, onlyShownClose: true, dragHandles: 0 },
    }));
    for (const phoneTabs of [undefined, { ...offline[0].phoneTabs, minimumTargetPixels: 24 }, { ...offline[0].phoneTabs, shownInView: false }]) {
      const phone = offline.map((result, index) => index === 0 ? { ...result, phoneTabs } : result);
      await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offline, mobile: phone, tablet: offline }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /Phone tab targets/u);
    }
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offline, mobile: offline, tablet: offline }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /offline document library/u);
    const withoutPreviewTime = offline.map(({ previewMilliseconds, ...result }) => result);
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offline, mobile: withoutPreviewTime, tablet: offline }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Startup, curation, preview and reload timings/u);
    await assertOriginal(nativeDestination);
    const libraryOnly = offline.map(result => ({ ...result, documentLibraryVerified: true }));
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: libraryOnly, mobile: offline, tablet: offline }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Keyboard undo and redo/u);
    const noArchive = libraryOnly.map(result => ({ ...result, curationHistoryVerified: true }));
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: noArchive, mobile: offline, tablet: offline }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Portable archive/u);
    const upload = photoUploadFixture();
    const drop = photoUploadFixture("drop");
    const model = placementFixture();
    const offlineLibrary = noArchive.map(result => ({ ...result, portableArchiveVerified: true, ...fixture.desktop,
      modelPlacement: { name: model.name, mediaType: model.mediaType, sha256: model.sha256, byteLength: model.bytes.length, verified: true, persisted: true, reset: true, painted: [44, 80, 46] },
      photoCaption: { sample: photo.keyboard.sample, persisted: photo.captionEdit[result.locale].value, restored: photo.keyboard.caption },
      photoUpload: { name: upload.name, mediaType: upload.mediaType, sha256: upload.sha256, byteLength: upload.bytes.length, persisted: true, decoded: true, cameraReversible: true, cameraFov: photo.calibration.editedFieldOfView, restoredAfterDelete: true, drop: { name: drop.name, mediaType: drop.mediaType, sha256: drop.sha256, byteLength: drop.bytes.length, persisted: true, decoded: true, offline: true } },
    }));
    for (const { profile, index, field, value } of fixture.offlinePreviewRefusals) {
      const expected = { desktop: offlineLibrary, mobile: offline, tablet: offline };
      const replacement = field === "colors" ? { offlinePreviewRaster: { ...onlineRaster, colors: value } } : { [field]: value };
      const wrong = expected[profile].map((result, i) => i === index ? { ...result, ...replacement } : result);
      assert.equal(lodash.isEqual(wrong, expected[profile]), false);
      await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, ...expected, [profile]: wrong }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /Offline preview/u);
      await assertOriginal(nativeDestination);
    }
    for (const { field, message } of fixture.missingDesktop) {
      for (const missing of [0, 1]) {
        const desktop = offlineLibrary.map((result, index) => index === missing ? { ...result, [field]: undefined } : result);
        await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop, mobile: offline, tablet: offline }));
        await assert.rejects(stage(source, nativeDestination, receiptPath), new RegExp(message, "u"));
        await assertOriginal(nativeDestination);
      }
    }
    for (const changedProof of [
      { stockCsv: { ...fixture.desktop.stockCsv, persisted: false }, expected: /Stock CSV.*durable reload/u },
      { gridKeyboard: { ...fixture.desktop.gridKeyboard, last: fixture.desktop.gridKeyboard.first }, expected: /Keyboard Grid selection/u },
      { gridKeyboard: { ...fixture.desktop.gridKeyboard, targetCount: 1 }, expected: /Keyboard Grid selection/u },
      { sliderHistory: { ...fixture.desktop.sliderHistory, undone: { ...fixture.desktop.sliderHistory.undone, value: "8" } }, expected: /Slider preview/u },
      { sliderHistory: { ...fixture.desktop.sliderHistory, redone: { ...fixture.desktop.sliderHistory.redone, dimensions: fixture.desktop.sliderHistory.before.dimensions } }, expected: /Slider preview/u },
      { sliderHistory: { ...fixture.desktop.sliderHistory, preview: fixture.desktop.sliderHistory.before }, expected: /Slider preview/u },
      { sliderHistory: { ...fixture.desktop.sliderHistory, preview: { ...fixture.desktop.sliderHistory.preview, readout: fixture.desktop.sliderHistory.before.readout } }, expected: /Slider preview/u },
      { modelPlacement: { ...offlineLibrary[0].modelPlacement, painted: [44, 0, 46] }, expected: /Painted model placement/u },
      { modelPlacement: { ...offlineLibrary[0].modelPlacement, reset: false }, expected: /Painted model placement/u },
      { photoUpload: { ...offlineLibrary[0].photoUpload, drop: { ...offlineLibrary[0].photoUpload.drop, offline: false } }, expected: /Dropped photo and device media persistence including offline reload/u },
      { stockDetails: { ...fixture.desktop.stockDetails, resetPersisted: false }, expected: /Stock Details editing/u },
      { photoUpload: { ...offlineLibrary[0].photoUpload, sha256: "ab".repeat(32) }, expected: /Picked photo, reversible calibration and device media persistence/u },
      { photoUpload: { ...offlineLibrary[0].photoUpload, cameraReversible: false }, expected: /reversible calibration/u },
      { photoUpload: { ...offlineLibrary[0].photoUpload, cameraFov: 54 }, expected: /reversible calibration/u },
      { photoUpload: { ...offlineLibrary[0].photoUpload, drop: { ...offlineLibrary[0].photoUpload.drop, decoded: false } }, expected: /Dropped photo and device media persistence/u },
      { photoCaption: { ...offlineLibrary[0].photoCaption, persisted: offlineLibrary[1].photoCaption.persisted }, expected: /Photo caption editing/u },
    ]) {
      const { expected, ...patch } = changedProof;
      const desktop = [{ ...offlineLibrary[0], ...patch }, offlineLibrary[1]];
      await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop, mobile: offline, tablet: offline }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), expected);
      await assertOriginal(nativeDestination);
    }
    for (const invalid of [undefined, viewerCopyRole.slice(0, 1), [{ ...viewerCopyRole[0], emptySelectionFault: undefined }, viewerCopyRole[1]], [viewerCopyRole[0], { ...viewerCopyRole[1], editorPressedAfterFirstClick: false }]]) {
      await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: offline, viewerCopyRole: invalid }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /Viewer Copy and first Editor click/u);
      await assertOriginal(nativeDestination);
    }
    for (const referenceId of [undefined, "unrelated"]) {
      const wrongHit = { ...fixture.desktop.photoPreview.pointer, hit: { referenceId, attempts: 4 } };
      const desktop = [{ ...offlineLibrary[0], photoPreview: { ...fixture.desktop.photoPreview, pointer: wrongHit } }, offlineLibrary[1]];
      await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop, mobile: offline, tablet: offline }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /Photo preview/u);
      await assertOriginal(nativeDestination);
    }
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: undefined }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /tablet browser profile/u);
    await assertOriginal(nativeDestination);
    for (const invalid of [undefined, gpuUnavailable.slice(0, 1), [{ ...gpuUnavailable[0], curationWithoutWebGLVerified: false }, gpuUnavailable[1]]]) {
      await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: offline, gpuUnavailable: invalid }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /GPU fallback/u);
      await assertOriginal(nativeDestination);
    }
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: offline }));
    const restockCase = { ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: offline };
    assert.deepEqual(lodash.map(restockExample, "locale"), lodash.map(restock.profiles, "locale"));
    for (const invalid of [undefined, lodash.reverse([...restockExample]), restockExample.slice(1)]) {
      await writeFile(receiptPath, JSON.stringify({ ...restockCase, restockExample: invalid }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /Restock and No example/u);
      await assertOriginal(nativeDestination);
    }
    for (const { field, value } of restock.refusals) {
      const wrong = { ...restockExample[1], [field]: value };
      assert.equal(lodash.isEqual(wrong, restockExample[1]), false);
      await writeFile(receiptPath, JSON.stringify({ ...restockCase, restockExample: [restockExample[0], wrong] }));
      await assert.rejects(stage(source, nativeDestination, receiptPath), /Restock and No example/u);
      await assertOriginal(nativeDestination);
    }
    await writeFile(receiptPath, JSON.stringify(restockCase));
    const changed = join(source, "assets", "pool.js");
    await writeFile(changed, data["assets/pool.js"].replace("[]", "{}"));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Native site digest changed/u);
    await assertOriginal(nativeDestination);
    await writeFile(changed, data["assets/pool.js"]);
    const cancelled = new Error("Pages staging cancelled");
    await assert.rejects(stage(source, nativeDestination, receiptPath, { signal: AbortSignal.abort(cancelled) }), cancelled);
    await assertOriginal(nativeDestination);
    const controller = new AbortController();
    const stagedManifest = join(nativeDestination, "semio-site.json");
    await assert.rejects(stage(source, nativeDestination, receiptPath, { signal: {
      throwIfAborted() {
        if (existsSync(stagedManifest)) controller.abort(cancelled);
        controller.signal.throwIfAborted();
      },
    } }), cancelled);
    await assertOriginal(nativeDestination);

    await assert.rejects(stage(source, nativeDestination, receiptPath, { failAfter: 5 }), /Simulated copy failure/u);
    await assertOriginal(nativeDestination);

    const collision = join(nativeDestination, "index.html");
    await writeFile(collision, "Existing work");
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Destination collision/u);
    assert.equal(await readFile(collision, "utf8"), "Existing work");
    await rm(collision);

    const nativePath = join(source, "semio-site.json");
    for (const invalid of ["../outside", "C:/escape", ".GiT/config", "assets/NUL.png", "INDEX.HTML"]) {
      await writeFile(nativePath, JSON.stringify({ ...nativeManifest, files: [...nativeFiles, { ...nativeFiles[0], path: invalid }] }));
      await assert.rejects(captureRelease(source), /Unsafe|reserved|Duplicate/u);
    }
    await writeFile(nativePath, JSON.stringify(nativeManifest));
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: offline, catalogue: catalogue.slice(0, -1) }));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Every catalogue module/u);
    await assertOriginal(nativeDestination);
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...native, desktop: offlineLibrary, mobile: offline, tablet: offline }));
    assert.equal(await stage(source, nativeDestination, receiptPath), native.files.length);
    assert.deepEqual(await captureRelease(nativeDestination), native);

    const interrupted = join(scratch, "interrupted");
    await checkout(interrupted);
    const childScript = `
      import { existsSync } from "node:fs";
      import { join } from "node:path";
      import { stage } from ${JSON.stringify(new URL("./stage-pages.mjs", import.meta.url).href)};
      const [source, destination, receipt] = process.argv.slice(1);
      const stagedManifest = join(destination, "semio-site.json");
      await stage(source, destination, receipt, { signal: {
        throwIfAborted() { if (existsSync(stagedManifest)) process.exit(92); },
      } });
    `;
    const child = spawnSync(process.execPath, ["-e", childScript, source, interrupted, receiptPath], {
      encoding: "utf8", timeout: 10_000,
    });
    assert.equal(child.status, 92, child.stderr);
    assert.ok(existsSync(join(interrupted, "semio-site.json")));
    assert.ok(!existsSync(join(interrupted, "index.html")));
    assert.equal(await stage(source, interrupted, receiptPath), native.files.length);
    assert.deepEqual(await captureRelease(interrupted), native);
    assert.equal(await readFile(join(interrupted, ".git", "HEAD"), "utf8"), "ref: refs/heads/main\n");
    assert.equal(await readFile(join(interrupted, "CNAME"), "utf8"), "sourcing.semio-tech.com\n");
    assert.equal(await readFile(join(interrupted, "README.md"), "utf8"), "# Pages\n");
    await writeFile(join(nativeDestination, "unrelated.txt"), "keep");
    const priorManifest = await readFile(join(nativeDestination, "semio-site.json"));
    const priorIndex = await readFile(join(nativeDestination, "index.html"));
    await writeFile(join(source, "assets", "new.js"), "new release");
    await rm(join(source, "assets", "pool.js"));
    const revisedData = { ...data, "assets/new.js": "new release" };
    delete revisedData["assets/pool.js"];
    revisedData["index.html"] = revisedData["index.html"].replace(site, "fedcba9876543210");
    await writeFile(join(source, "index.html"), revisedData["index.html"]);
    const revisedRows = Object.entries(revisedData).map(([path, text]) => ({
      path, bytes: Buffer.byteLength(text), sha256: createHash("sha256").update(text).digest("hex"),
    }));
    await writeFile(nativePath, JSON.stringify({ version: 1, site: "fedcba9876543210", bytes: revisedRows.reduce((n, row) => n + row.bytes, 0), files: revisedRows }));
    const revised = await captureRelease(source);
    await writeFile(receiptPath, JSON.stringify({ ...receipt, ...revised, desktop: offlineLibrary, mobile: offline, tablet: offline }));

    const invalidManifest = JSON.parse(priorManifest);
    invalidManifest.extra = true;
    await writeFile(join(nativeDestination, "semio-site.json"), JSON.stringify(invalidManifest));
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Invalid site ownership manifest/u);
    await writeFile(join(nativeDestination, "semio-site.json"), priorManifest);
    await writeFile(join(nativeDestination, "assets", "pool.js"), "tampered");
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Owned file changed/u);
    await writeFile(join(nativeDestination, "assets", "pool.js"), data["assets/pool.js"]);
    await writeFile(join(nativeDestination, "assets", "new.js"), "unowned");
    await assert.rejects(stage(source, nativeDestination, receiptPath), /Destination collision/u);
    await rm(join(nativeDestination, "assets", "new.js"));
    await assert.rejects(stage(source, nativeDestination, receiptPath, { failAfter: 3 }), /Simulated copy failure/u);
    assert.deepEqual(await readFile(join(nativeDestination, "semio-site.json")), priorManifest);
    assert.deepEqual(await readFile(join(nativeDestination, "index.html")), priorIndex);
    assert.deepEqual(await captureRelease(nativeDestination), native);
    assert.equal(await readFile(join(nativeDestination, "unrelated.txt"), "utf8"), "keep");
    assert.equal(await stage(source, nativeDestination, receiptPath), revised.files.length);
    assert.deepEqual(await captureRelease(nativeDestination), revised);
    assert.deepEqual(lodash.difference(native.files.map(file => file.path), revised.files.map(file => file.path)), ["assets/pool.js"]);
    assert.deepEqual(lodash.difference(revised.files.map(file => file.path), native.files.map(file => file.path)), ["assets/new.js"]);
    assert.equal(existsSync(join(nativeDestination, "assets", "pool.js")), false);
    assert.equal(await readFile(join(nativeDestination, "unrelated.txt"), "utf8"), "keep");
    assert.equal(await readFile(join(nativeDestination, "CNAME"), "utf8"), "sourcing.semio-tech.com\n");
    assert.equal(await readFile(join(nativeDestination, "README.md"), "utf8"), "# Pages\n");
    const replacementChild = spawnSync(process.execPath, ["-e", childScript.replace("existsSync(stagedManifest)", "!existsSync(join(destination, \"assets\", \"pool.js\"))"), source, interrupted, receiptPath], {
      encoding: "utf8", timeout: 10_000,
    });
    assert.equal(replacementChild.status, 92, replacementChild.stderr);
    assert.equal(await stage(source, interrupted, receiptPath), revised.files.length);
    assert.deepEqual(await captureRelease(interrupted), revised);
  } finally {
    await rm(scratch, { recursive: true, force: true });
    await rmdir(generated).catch(error => {
      if (error.code !== "ENOTEMPTY") throw error;
    });
  }
}

if (import.meta.main) {
  await testStaging();
  console.log("Pages staging checks passed.");
}
