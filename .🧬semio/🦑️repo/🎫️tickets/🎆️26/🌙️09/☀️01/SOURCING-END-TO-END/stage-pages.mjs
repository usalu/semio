import { photoUploadFixture } from "./pages-photo-upload-sample.mjs";
import { placementFixture } from "./pages-placement-sample.mjs";
import { gridKeyboardVerified } from "./pages-grid-keyboard.mjs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants, createReadStream } from "node:fs";
import { copyFile, lstat, mkdir, readFile, realpath } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { assertStaticSiteInstallationPathsV1, installPreparedStaticSiteV1, prepareStaticSiteInstallationV1, recoverStaticSite, withStaticSitePublicationLockV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";
import catalogue from "./pages-catalogue.json" with { type: "json" };
import photoFixture from "./pages-photo-preview.json" with { type: "json" };
import restockTerms from "./pages-restock-example.json" with { type: "json" };

export const productionCatalogue = Object.freeze([...catalogue.typology, ...catalogue.recipe].sort());

const artifactFile = ".semio-artifact.json";
const siteFile = "semio-site.json";
const maximumFileBytes = 100 * 1024 ** 2;
const owner = "os-dev:sourcing:react";
const preserved = new Set([".git", ".github", "cname", "readme.md"]);
const devices = /^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu;
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");

function validatePath(file) {
  assert.equal(typeof file, "string", "The release manifest must name files");
  const parts = file.split("/");
  assert.ok(!preserved.has(parts[0].toLowerCase()), `Pages metadata is reserved: ${file}`);
  for (const part of parts) {
    assert.ok(
      part && part !== "." && part !== ".." && part.toLowerCase() !== ".git" &&
      !/[\\:<>"|?*\x00-\x1f]/u.test(part) && !/[ .]$/u.test(part) && !devices.test(part),
      `Unsafe Pages path: ${file}`,
    );
  }
}

function admitPortablePath(roster, file, message) {
  validatePath(file);
  const parts = file.split("/");
  let path = "";
  for (const [index, part] of parts.entries()) {
    path = path ? path + "/" + part : part;
    const key = path.normalize("NFC").toLowerCase();
    const leaf = index === parts.length - 1;
    const previous = roster.get(key);
    assert.ok(previous === undefined || !leaf && !previous.leaf && previous.path === path, `${message}: ${file}`);
    if (previous === undefined) roster.set(key, { path, leaf });
  }
}

async function directory(path) {
  assert.ok((await lstat(path)).isDirectory(), `Expected a real directory: ${path}`);
}

async function plainFileStat(path) {
  const stat = await lstat(path);
  assert.ok(stat.isFile(), `Expected a regular file: ${path}`);
  assert.ok(stat.size <= maximumFileBytes, `File exceeds GitHub's 100 MiB limit: ${path}`);
  return stat;
}

async function plainFile(path) {
  await plainFileStat(path);
  return readFile(path);
}

async function fingerprintFile(path, signal) {
  const stat = await plainFileStat(path);
  const digest = createHash("sha256");
  let bytes = 0;
  for await (const chunk of createReadStream(path, { highWaterMark: 256 * 1024 })) {
    signal?.throwIfAborted();
    bytes += chunk.length;
    assert.ok(bytes <= stat.size, `File grew while it was read: ${path}`);
    digest.update(chunk);
  }
  signal?.throwIfAborted();
  assert.equal(bytes, stat.size, `File changed size while it was read: ${path}`);
  return { bytes, sha256: digest.digest("hex") };
}

function parentPaths(root, file) {
  const parts = file.split("/").slice(0, -1);
  const parents = [];
  let path = root;
  for (const part of parts) {
    path = join(path, part);
    parents.push(path);
  }
  return parents;
}

async function exists(path) {
  try {
    await lstat(path);
    return true;
  } catch (error) {
    if (error.code === "ENOENT") return false;
    throw error;
  }
}

/** 📋️ Reads the owned file roster from the static publisher or browser distribution. */
export async function readReleaseInventory(root) {
  const file = await exists(join(root, siteFile)) ? siteFile : artifactFile;
  const metadata = await plainFile(join(root, file));
  const manifest = JSON.parse(metadata);
  assert.equal(manifest.version, 1, "Unknown release manifest version");
  assert.ok(Array.isArray(manifest.files) && manifest.files.length > 0, "Empty release manifest");
  const site = file === siteFile;
  if (site) {
    assert.match(manifest.site, /^[a-f0-9]{16}$/u, "Invalid native site identity");
    const index = (await plainFile(join(root, "index.html"))).toString("utf8");
    assert.ok(index.includes('<link rel="canonical" href="https://sourcing.semio-tech.com/">'), "Wrong native site custom domain");
    assert.ok(index.includes(`<meta name="semio-site" content="${manifest.site}">`), "Native site entry has the wrong identity");
  } else {
    assert.equal(manifest.owner, owner);
  }
  const rows = site ? manifest.files : manifest.files.map(path => ({ path }));
  const names = new Map();
  admitPortablePath(names, file, "Duplicate or conflicting release path");
  for (const row of rows) {
    admitPortablePath(names, row.path, "Duplicate or conflicting release path");
    if (site) {
      assert.match(row.sha256, /^[a-f0-9]{64}$/u, `Invalid native site digest: ${row.path}`);
      assert.ok(Number.isSafeInteger(row.bytes) && row.bytes >= 0, `Invalid native site size: ${row.path}`);
    }
  }
  for (const entry of ["index.html", "404.html", ".nojekyll"]) {
    assert.ok(rows.some(row => row.path === entry), `Missing Pages entry: ${entry}`);
  }
  if (site) {
    assert.equal(rows.reduce((sum, row) => sum + row.bytes, 0), manifest.bytes, "Native site byte total differs from its manifest");
  }
  return { file, metadata, rows, site };
}

/** 🧾️ Fingerprints every file declared by the exact Sourcing release. */
export async function captureRelease(source, { signal, requireNative = false } = {}) {
  signal?.throwIfAborted();
  const root = await realpath(source);
  const inventory = await readReleaseInventory(root);
  if (requireNative) assert.ok(inventory.site, "A native Pages site is required for release verification");
  const files = [{ path: inventory.file, sha256: sha256(inventory.metadata) }];
  let total = inventory.metadata.length;
  for (const row of inventory.rows) {
    signal?.throwIfAborted();
    for (const path of parentPaths(root, row.path)) await directory(path);
    const fingerprint = await fingerprintFile(join(root, row.path), signal);
    if (inventory.site) {
      assert.equal(fingerprint.bytes, row.bytes, `Native site size changed: ${row.path}`);
      assert.equal(fingerprint.sha256, row.sha256, `Native site digest changed: ${row.path}`);
    }
    total += fingerprint.bytes;
    files.push({ path: row.path, sha256: fingerprint.sha256 });
  }
  signal?.throwIfAborted();
  assert.ok(total <= 1_000_000_000, "Site exceeds GitHub Pages’ 1 GB limit");
  return { version: 1, owner, files };
}

async function previousSite(root, signal) {
  const path = join(root, siteFile);
  if (!await exists(path)) return [];
  const manifest = JSON.parse(await plainFile(path));
  assert.deepEqual(Object.keys(manifest).sort(), ["bytes", "files", "site", "version"], "Invalid site ownership manifest");
  assert.equal(manifest.version, 1, "Invalid site ownership manifest");
  assert.match(manifest.site, /^[0-9a-f]{16}$/u, "Invalid site ownership manifest");
  assert.ok(Number.isSafeInteger(manifest.bytes) && manifest.bytes >= 0 && Array.isArray(manifest.files), "Invalid site ownership manifest");
  const keys = new Map();
  admitPortablePath(keys, siteFile, "Invalid site ownership manifest");
  let total = 0;
  for (const file of manifest.files) {
    assert.deepEqual(Object.keys(file).sort(), ["bytes", "path", "sha256"], "Invalid site ownership manifest");
    admitPortablePath(keys, file.path, "Invalid site ownership manifest");
    assert.ok(Number.isSafeInteger(file.bytes) && file.bytes >= 0, "Invalid site ownership manifest");
    assert.match(file.sha256, /^[0-9a-f]{64}$/u, "Invalid site ownership manifest");
    total += file.bytes;
    assert.ok(Number.isSafeInteger(total), "Invalid site ownership manifest");
    signal?.throwIfAborted();
    for (const parent of parentPaths(root, file.path)) if (await exists(parent)) await directory(parent);
    const target = join(root, file.path);
    if (await exists(target)) assert.equal((await fingerprintFile(target, signal)).sha256, file.sha256, `Owned file changed: ${file.path}`);
  }
  assert.equal(total, manifest.bytes, "Invalid site ownership manifest");
  return [...manifest.files.map(file => file.path), siteFile];
}

/** 📱️ Requires observed labelled, reachable touch controls in the narrow release profile. */
export function phoneTabsVerified(evidence) {
  return Number.isSafeInteger(evidence?.namedTabs) && evidence.namedTabs >= 2 &&
    Number.isFinite(evidence.minimumTargetPixels) && evidence.minimumTargetPixels >= 44 &&
    evidence.shownInView === true && evidence.onlyShownClose === true && evidence.dragHandles === 0;
}

/** 📋️ Require the user-visible evidence needed to issue and stage a Pages release receipt. */
export function assertReleaseBrowserEvidence(receipt) {
  assert.equal(receipt.browserVerified, true, "Browser verification receipt required");
  assert.deepEqual(receipt.catalogue, productionCatalogue, "Every catalogue module must pass browser verification");
  const paintedRaster = raster => raster && Number.isSafeInteger(raster.width) && raster.width >= 32 &&
    Number.isSafeInteger(raster.height) && raster.height >= 32 && Number.isSafeInteger(raster.colors) && raster.colors >= 4 &&
    /^[0-9a-f]{64}$/u.test(raster.sha256);
  for (const [device, profile] of Object.entries({ desktop: receipt.desktop, mobile: receipt.mobile, tablet: receipt.tablet })) {
    assert.deepEqual(profile?.map(result => result.locale), ["en-US", "de-DE"], "Both locales must pass the " + device + " browser profile");
    assert.ok(profile.every(result => result.offlineVerified === true), "Offline reload must pass in both locales and browser profiles");
    assert.ok(profile.every(result => paintedRaster(result.previewRaster) &&
      Number.isFinite(result.previewOrbitDistance) && result.previewOrbitDistance > 0.02),
    "A painted preview must respond to its " + device + " input in both locales");
    assert.ok(profile.every(result => paintedRaster(result.offlinePreviewRaster) &&
      Number.isSafeInteger(result.offlinePreviewMilliseconds) && result.offlinePreviewMilliseconds >= 0),
    "Offline preview must paint in both locales in the " + device + " browser profile");
  }
  assert.ok(receipt.mobile.every(result => phoneTabsVerified(result.phoneTabs)), "Phone tab targets must pass in both locales");
  assert.deepEqual(receipt.viewerCopyRole?.map(result => result.locale), ["en-US", "de-DE"], "Viewer Copy and first Editor click must pass in both locales");
  assert.ok(receipt.viewerCopyRole.every(result => result.viewerPressed === true && result.emptySelectionFault === "clipboard.copy.empty-selection" && result.editorPressedAfterFirstClick === true), "Viewer Copy and first Editor click evidence is required in both locales");
  const timingFields = ["firstRowMilliseconds", "curationMilliseconds", "previewMilliseconds", "warmReloadMilliseconds", "offlineReloadMilliseconds"];
  assert.ok([receipt.desktop, receipt.mobile, receipt.tablet].every(profile =>
    profile.every(result => timingFields.every(key => Number.isSafeInteger(result[key]) && result[key] >= 0))),
  "Startup, curation, preview and reload timings must be present in both locales and every browser profile");
  const restock = receipt.restockExample;
  assert.deepEqual(restock?.map(result => result.locale), restockTerms.map(terms => terms.locale), "Restock and No example must pass in both locales");
  assert.ok(restock.every((result, index) =>
    Number.isSafeInteger(result.initialRows) && result.initialRows > 0 &&
    Number.isSafeInteger(result.rowsAfterRestockSignal) && result.rowsAfterRestockSignal >= 0 &&
    (typeof result.operationKey === "string" && /^framework\.operation\.[a-f0-9]{16}$/u.test(result.operationKey) || result.rowsAfterRestockSignal > result.initialRows) &&
    Number.isSafeInteger(result.emptyCommit) && result.emptyCommit > 0 && Number.isSafeInteger(result.restoredCommit) && result.restoredCommit > 0 && result.restoredCommit !== result.emptyCommit &&
    result.emptyRows === 0 && result.viewerPressed === true && result.editorPressed === true &&
    result.restoredExample === restockTerms[index].example && Number.isSafeInteger(result.restoredRows) && result.restoredRows > 0
  ), "Restock and No example must preserve the empty document through role changes and restore the demo in both locales");
  assert.ok(receipt.desktop.every(result => result.documentLibraryVerified === true), "The offline document library must pass in both locales");
  assert.ok(receipt.desktop.every(result => result.curationHistoryVerified === true), "Keyboard undo and redo must pass in both locales");
  assert.ok(receipt.desktop.every(result => result.portableArchiveVerified === true), "Portable archive restoration and refusal must pass in both locales");
  assert.ok(receipt.desktop.every(result => result.freshHistoryVerified === true), "Fresh history must pass in both locales");
  assert.ok(receipt.desktop.every(({ previewKeyboardZoom: zoom }) =>
    Number.isFinite(zoom) && zoom > 0 && Math.abs(zoom - 1) > 0.075), "Keyboard preview zoom must pass in both locales");
  assert.ok(receipt.desktop.every(({ gridKeyboard }) => gridKeyboardVerified(gridKeyboard)), "Keyboard Grid selection must pass in both locales");
  assert.ok(receipt.desktop.every(({ stockDetails: details }) => {
    const values = [details?.initial, details?.selected, details?.reset];
    return details?.resetPersisted === true && values.every(value => typeof value === "string" && value.trim().length) && new Set(values).size === values.length;
  }), "Stock Details editing, reload and reset must pass in both locales");
  assert.ok(receipt.desktop.every(({ sliderHistory: history }) => {
    const { before, preview, after, undone, redone } = history ?? {};
    const valid = state => state && [state.value, state.readout, state.dimensions].every(value => typeof value === "string" && value.trim().length > 0);
    const same = (left, right) => ["value", "readout", "dimensions"].every(key => left[key] === right[key]);
    return history?.row === "wood-slabs-clt-160-5s" && [before, preview, after, undone, redone].every(valid) &&
      before.value === before.readout && after.value === after.readout && preview.dimensions !== before.dimensions && preview.readout !== before.readout &&
      after.value !== before.value && after.dimensions !== before.dimensions && same(before, undone) && same(after, redone);
  }), "Slider preview and single undo/redo must update Details and Pool in both locales");
  assert.ok(receipt.desktop.every(({ stockCsv: csv }) => csv?.invalidRowRefused === true && csv.persisted === true &&
    Number.isSafeInteger(csv.lines) && csv.lines > 1 && Number.isSafeInteger(csv.bytes) && csv.bytes > 0 &&
    Number.isSafeInteger(csv.availability) && csv.availability >= 0), "Stock CSV import, export, durable reload and invalid-row refusal must pass in both locales");
  assert.ok(receipt.desktop.every(({ locale, photoCaption }) => photoCaption?.sample === photoFixture.keyboard.sample &&
    photoCaption.persisted === photoFixture.captionEdit[locale]?.value && photoCaption.restored === photoFixture.keyboard.caption),
  "Photo caption editing, reload and restoration must pass in both locales");
  const sampleUpload = photoUploadFixture();
  assert.ok(receipt.desktop.every(({ photoUpload }) => photoUpload?.persisted === true && photoUpload.decoded === true && photoUpload.cameraReversible === true && photoUpload.cameraFov === photoFixture.calibration.editedFieldOfView && photoUpload.restoredAfterDelete === true && photoUpload.name === sampleUpload.name &&
    photoUpload.mediaType === sampleUpload.mediaType && photoUpload.sha256 === sampleUpload.sha256 && photoUpload.byteLength === sampleUpload.bytes.length),
  "Picked photo, reversible calibration and device media persistence must pass in both locales");
  const placedModel = placementFixture();
  assert.ok(receipt.desktop.every(({ modelPlacement: model }) => model?.verified === true && model.persisted === true &&
    model.reset === true && model.name === placedModel.name && model.mediaType === placedModel.mediaType &&
    model.sha256 === placedModel.sha256 && model.byteLength === placedModel.bytes.length &&
    Array.isArray(model.painted) && model.painted.length === 3 && model.painted.every(count => Number.isSafeInteger(count) && count >= 20)),
  "Painted model placement, reload and reset must pass in both locales");
  const droppedSample = photoUploadFixture("drop");
  assert.ok(receipt.desktop.every(({ photoUpload: { drop } }) => drop?.persisted === true && drop.decoded === true && drop.offline === true && drop.name === droppedSample.name &&
    drop.mediaType === droppedSample.mediaType && drop.sha256 === droppedSample.sha256 && drop.byteLength === droppedSample.bytes.length),
  "Dropped photo and device media persistence including offline reload must pass in both locales");
  const matchesPhoto = (observed, expected) => observed?.selected === true && observed.sample === expected.sample &&
    Array.isArray(observed.position) && observed.position.length === 3 && observed.position.every(Number.isFinite) &&
    Math.hypot(...observed.position.map((value, axis) => value - expected.position[axis])) <= photoFixture.positionTolerance;
  assert.ok(receipt.desktop.every(({ photoPreview }) => matchesPhoto(photoPreview?.keyboard, photoFixture.keyboard) &&
    matchesPhoto(photoPreview?.pointer, photoFixture.pointer) && photoPreview.pointer.hit?.referenceId === photoFixture.pointer.referenceId &&
    Number.isSafeInteger(photoPreview.pointer.hit.attempts) && photoPreview.pointer.hit.attempts >= 1 && photoPreview.pointer.hit.attempts <= 50),
  "Photo preview keyboard and physical camera selection must pass in both locales");
  assert.deepEqual(receipt.gpuUnavailable?.map(result => result.locale), ["en-US", "de-DE"], "GPU fallback must pass in both locales");
  assert.ok(receipt.gpuUnavailable.every(result => result.curationWithoutWebGLVerified === true), "GPU fallback must preserve curation in both locales");
}

/** 📦️ Stage one browser-verified artifact into the Pages checkout. */
export async function stage(source, destination, receiptPath, { failAfter, signal } = {}) {
  signal?.throwIfAborted();
  const from = await realpath(source);
  const to = await realpath(destination);
  assert.ok(from !== to && !from.startsWith(to + sep) && !to.startsWith(from + sep), "Use separate source and destination directories");
  await directory(join(to, ".git"));
  assert.equal((await plainFile(join(to, "CNAME"))).toString().trim(), "sourcing.semio-tech.com", "Wrong Pages custom domain");

  const receipt = JSON.parse(await readFile(receiptPath, "utf8"));
  assert.ok(await exists(join(from, siteFile)), "A native Pages site is required for staging");
  assertReleaseBrowserEvidence(receipt);
  const actual = await captureRelease(from, { signal });
  assert.deepEqual({ version: receipt.version, owner: receipt.owner, files: receipt.files }, actual, "The release changed since browser verification");

  const workspace = join(dirname(from), "s-" + sha256(to).slice(0, 12));
  return withStaticSitePublicationLockV1(to, async checkout => {
    const installation = { checkout, workspace };
    const names = actual.files.map(file => file.path).filter(path => path !== "index.html").concat("index.html");
    const remove = await previousSite(checkout, signal);
    const owned = new Set(remove);
    assertStaticSiteInstallationPathsV1(installation, [...remove, ...names]);
    for (const path of names) {
      signal?.throwIfAborted();
      for (const parent of parentPaths(checkout, path)) {
        if (await exists(parent)) await directory(parent);
      }
      assert.ok(owned.has(path) || !await exists(join(checkout, path)), `Destination collision: ${join(checkout, path)}`);
    }

    const { staged } = await prepareStaticSiteInstallationV1(installation);
    try {
      for (const { path, sha256: expected } of actual.files) {
        signal?.throwIfAborted();
        for (const parent of parentPaths(from, path)) await directory(parent);
        const source = join(from, path), target = join(staged, path);
        await plainFileStat(source);
        await mkdir(dirname(target), { recursive: true });
        signal?.throwIfAborted();
        await copyFile(source, target, constants.COPYFILE_EXCL);
        assert.equal((await fingerprintFile(target, signal)).sha256, expected, `Copy verification failed: ${path}`);
      }
      await installPreparedStaticSiteV1(installation, { remove, add: names }, {
        signal,
        progress(done) {
          if (done === failAfter) throw new Error("Simulated copy failure");
        },
      });
    } catch (error) {
      try { await recoverStaticSite(installation); }
      catch (recovery) { throw new AggregateError([error, recovery], "Staging and rollback failed"); }
      throw error;
    }
    return names.length;
  }, { workspace });
}

if (import.meta.main) {
  const [source, destination, receipt, ...rest] = process.argv.slice(2);
  assert.ok(source && destination && receipt && !rest.length, "Usage: stage-pages.mjs SOURCE DESTINATION RECEIPT");
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("Pages staging cancelled"));
  process.on("SIGINT", cancel);
  process.on("SIGTERM", cancel);
  try {
    console.log(`Staged ${await stage(source, destination, receipt, { signal: controller.signal })} files.`);
  } catch (error) {
    console.error(error);
    process.exitCode = controller.signal.aborted && error === controller.signal.reason ? 130 : 1;
  } finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
}
