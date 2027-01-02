import { sameReconstructionWitnessV1 } from "./🧪️remodel-live-journey/📜️reconstruction-witness.mjs";
/** 🧭️ Verifies Remodel browser journeys against a pinned authored Pages site and optimized core. */
import { completeNativeCopyRootsV1, largePortableExtentV1, nativeArchiveIdentityV1 } from "./🧪️remodel-live-journey/📜️copy-witness.mjs";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { focusedFileSha256V1 } from "./🧪️remodel-live-journey/📜️focused-browser-auth.mjs";
import { servePagesV1 } from "./📜️pages-server.mjs";
import { parseAuthoredSiteAuditV1 } from "./🧪️remodel-live-journey/📜️authored-site-pins.mjs";
import { completeLocalRecoveryV1 } from "./🧪️remodel-live-journey/📜️local-recovery.mjs";
import multiPhotoPlanes from "./🧪️multi-photo-planes.json" with { type: "json" };

const sha256 = /^[a-f0-9]{64}$/u;
const fingerprint = bytes => createHash("sha256").update(bytes).digest("hex");

const editing = [
  "tool-presets", "tool-guidance", "tool-export-formats", "tool-export-options", "tool-export-cancel",
  "tool-edit-simplify", "tool-edit-smooth", "tool-edit-fill-holes", "tool-edit-remove-small", "tool-edit-keep-largest", "tool-edit-flip-normals",
  "tool-display-modes", "tool-camera-view", "tool-camera-pick", "tool-inspection", "tool-match-zoom",
  "tool-align-scale", "tool-ground-points", "tool-origin-point", "tool-ground-auto",
  "tool-region-crop", "tool-region-handles", "tool-face-delete", "tool-face-verbs",
  "tool-viewer-display", "tool-viewer-previews", "tool-empty-state", "tool-reload-notice", "tool-german-panels", "tool-retake-advice",
].join(",");

const groups = [
  ["large-prepare", "chromium", "shell-large-archive-prepare"],
  ["canonical", "chromium", "shell-canonical-examples,shell-canonical-examples-catalog,shell-examples-keyboard-only,shell-examples-touch,shell-menu-keyboard-focus,shell-menu-tab-dismissal,tool-accessibility"],
  ["webkit", "webkit", "shell-canonical-examples,shell-menu-keyboard-focus,shell-menu-tab-dismissal,shell-width-375,shell-width-768,shell-two-tabs,shell-two-tabs-pending-edit,shell-model-controls,shell-model-keyboard"],
  ["firefox", "firefox", "shell-canonical-examples"],
  ["reopen", "chromium", "shell-reopen-finished,shell-reopen-finished-german,shell-reopen-glb,shell-reopen-photos,shell-reopen-hidden"],
  ["webkit-reopen", "webkit", "shell-reopen-finished,shell-reopen-finished-german,shell-reopen-glb,shell-reopen-photos"],
  ["shell", "chromium", "boot,german,shell-not-found,shell-empty-window,shell-width-375,shell-width-768"],
  ["samples", "chromium", "shell-sample,shell-model-controls,shell-export-finished,tool-export-finished-obj-1024,shell-model-keyboard,shell-export-grid"],
  ["documents", "chromium", "shell-autosave,shell-documents,shell-library-duplicate"],
  ["media", "chromium", "import-photo-mime,import-large,sizes,unusable,viewer"],
  ["storage", "chromium", "shell-storage-full,shell-storage-refused,shell-two-tabs,shell-two-tabs-pending-edit,shell-dismiss-finished,shell-dismiss-aborted"],
  ["editing", "chromium", editing],
  ["video", "chromium", "video", ["--max-repeats", "1"]],
  ["reconstruct", "chromium", "import,run,results,point-quality,model-window,export-mesh-fresh,undo-redo,save-reconstruction,export-mesh,document,shell-reopen-reconstruction", ["--source", "import"]],
  ["large-reopen", "chromium", "shell-large-archive,shell-large-archive-copy"],
];

/** 🧪️ Gives the same required browser groups to the verifier and the Pages installer. */
export function remodelBrowserGroupsV1(format) {
  const recovery = format === "split-gzip" ? "authored-download-500,authored-download-corrupt" : "authored-download-500";
  return [...groups, ["recovery", "chromium", recovery]];
}

/** 🧰️ Preserves the authored application and requires both saved-document opening paths. */
export function remodelBrowserRunEnvironmentV1(environment, grid) {
  const env = { ...environment, SEMIO_REMODEL_OPEN_ROUTE: "both", SEMIO_REMODEL_OPEN_PROBE_MS: "60000", SEMIO_REMODEL_EXPORT_FIXTURE: grid };
  for (const flag of [
    "SEMIO_PLAYGROUND_COPY", "SEMIO_REMODEL_DIAGNOSTIC", "SEMIO_REMODEL_TRACE_RUNTIME",
    "SEMIO_REMODEL_IMPORT_OVERLAY", "SEMIO_REMODEL_IMPORT_DIAGNOSTICS", "SEMIO_REMODEL_IMPORT_DIAGNOSTIC_FAST",
    "SEMIO_REMODEL_WHEEL_DIAGNOSTIC", "SEMIO_REMODEL_EXPORT_FIXTURE_TEXTURE", "SEMIO_CAPTURE_FOLDER_ARCHIVE",
    "SEMIO_BROWSER_FOLDER_ONLY", "SEMIO_BROWSER_DEFER_RESIZE", "SEMIO_BROWSER_RESIZE_RECENT",
    "SEMIO_BROWSER_TRACE_FOLDER", "SEMIO_BROWSER_TRACE_RESIZE",
  ]) delete env[flag];
  return env;
}

const reopenSteps = ["shell-reopen-finished", "shell-reopen-finished-german", "shell-reopen-glb", "shell-reopen-photos", "shell-reopen-hidden"];

function completedReopenWithinBudget(open) {
  return open?.cover === true && Number.isFinite(open.ms) && open.ms >= 0 && open.ms <= 60000;
}

function completeReopen(details) {
  return details?.route === "both" && details.before && [details.reloaded, details.listed].every(completedReopenWithinBudget);
}

/** 🪪️ Checks that the requested steps, route and native core were observed together. */
export function validateJourneyEvidenceV1(report, { audit, origin, browser, steps, largeReceipt }) {
  const { core, passed } = report;
  const route = core?.browserRoute;
  if (passed !== true || report.browser !== browser || report.url !== origin ||
      core?.candidateReceiptSha256 !== audit.candidateReceiptSha256 || core?.runtimeManifestSha256 !== audit.runtimeManifestSha256 ||
      core?.sha256 !== audit.core.sha256 || route?.sha256 !== audit.core.sha256 || route.bytes !== audit.core.bytes ||
      route.split !== (audit.core.format === "split-gzip") || route.contentType !== "application/octet-stream") {
    throw Error(`Evidence does not match the pinned ${browser} site and core`);
  }
  const rows = report.steps;
  if (!Array.isArray(rows)) throw Error(`Missing browser verification steps for ${browser}`);
  for (const step of reopenSteps.filter(name => steps.includes(name))) {
    const proof = rows.find(row => row.id === step)?.details;
    const opens = step === "shell-reopen-hidden" ? [proof?.finished, proof?.photos] : [proof];
    if (!opens.every(completeReopen)) throw Error(`Evidence is incomplete for both saved-document routes: ${step}`);
  }
  for (const [mode, locale] of [["500", "en-US"], ["corrupt", "de-DE"]]) {
    const step = "authored-download-" + mode;
    if (steps.includes(step) && !completeLocalRecoveryV1(rows.find(row => row.id === step)?.details, audit.core, mode, locale)) {
      throw Error(`Incomplete authored recovery evidence: ${step}`);
    }
  }
  if (steps.includes("shell-reopen-reconstruction")) {
    const reference = rows.find(row => row.id === "export-mesh")?.details?.witness;
    const imported = rows.find(row => row.id === "document")?.details?.importedExport;
    const reopened = rows.find(row => row.id === "shell-reopen-reconstruction")?.details;
    if (!reopened?.before || ![reopened.reloaded, reopened.listed].every(completedReopenWithinBudget)) {
      throw Error("Saved reconstruction reopen timing or progress is incomplete or outside the budget");
    }
    if (![imported, reopened.reloadedExport, reopened.listedExport].every(proof => sameReconstructionWitnessV1(reference, proof))) {
      throw Error("Saved reconstruction export evidence is incomplete or differs");
    }
    if (!sameSavedThumbnailV1(reopened.beforeThumbnail, reopened.listedThumbnail)) {
      throw Error("Saved reconstruction thumbnail evidence is incomplete or differs");
    }
  }
  if (steps.includes("shell-export-grid")) {
    const exported = rows.find(row => row.id === "shell-export-grid")?.details;
    if (exported?.vertices !== 80320 || exported.triangles !== 159500) throw Error("Grid export evidence is incomplete");
  }
  if (steps.includes("shell-library-duplicate")) {
    const duplicate = rows.find(row => row.id === "shell-library-duplicate")?.details;
    if (duplicate?.reopenedPhotos !== 3 || !completeNativeCopyRootsV1(duplicate.nativeRoots) ||
      !duplicate.identities?.original || !duplicate.identities.copy || duplicate.identities.original === duplicate.identities.copy) {
      throw Error("Library Duplicate evidence is incomplete");
    }
  }
  if (steps.includes("shell-large-archive") || steps.includes("shell-large-archive-copy")) {
    if (!largeReceipt || !sha256.test(largeReceipt.sha256 ?? "") || !sha256.test(largeReceipt.portableSha256 ?? "") ||
        !Number.isSafeInteger(largeReceipt.bytes) || largeReceipt.bytes <= 8388608 || !Number.isSafeInteger(largeReceipt.photos) || largeReceipt.photos < 36 ||
        !Number.isSafeInteger(largeReceipt.vertices) || largeReceipt.vertices < 102051 || !Number.isSafeInteger(largeReceipt.triangles) || largeReceipt.triangles < 159296) throw Error("A complete large archive preparation receipt is required");
  }
  if (steps.includes("shell-large-archive")) {
    const proof = rows.find(row => row.id === "shell-large-archive")?.details;
    if (proof?.archiveSha256 !== largeReceipt.sha256 || proof.portableSha256 !== largeReceipt.portableSha256 || proof.archiveBytes !== largeReceipt.bytes ||
        proof.before?.photos !== largeReceipt.photos ||
        !proof.before?.results?.[0]?.includes(largeReceipt.vertices + " vertices, " + largeReceipt.triangles + " triangles") ||
        !completedReopenWithinBudget(proof.reloaded)) throw Error("Large archive reopen evidence is incomplete");
  }
  if (steps.includes("shell-large-archive-copy")) {
    const proof = rows?.find(row => row.id === "shell-large-archive-copy")?.details;
    if (proof?.fixtureSha256 !== largeReceipt.sha256 || (largeReceipt.portableSha256 && proof.portableSha256 !== largeReceipt.portableSha256) || proof.before?.photos !== largeReceipt.photos ||
        !proof.before?.results?.[0]?.includes(largeReceipt.vertices + " vertices, " + largeReceipt.triangles + " triangles") ||
        !Number.isSafeInteger(proof?.canonicalBytes) || proof.canonicalBytes <= 8388608 ||
        typeof proof.identities?.original !== "string" || !proof.identities.original ||
        typeof proof.identities?.copy !== "string" || !proof.identities.copy || proof.identities.original === proof.identities.copy ||
        !completeNativeCopyRootsV1(proof.nativeRoots) ||
        !proof.before || JSON.stringify(proof.before) !== JSON.stringify(proof.copied) || JSON.stringify(proof.before) !== JSON.stringify(proof.retained)) {
      throw Error("Large archive copy evidence is incomplete");
    }
  }
  if (rows.some(row => row.status !== "passed") ||
      steps.some(step => !rows.some(row => row.id.replace(/#[1-9]\d*$/u, "") === step))) {
    throw Error(`Evidence is incomplete for the requested ${browser} steps`);
  }
}

const focusedGroups = ["fresh", "estimate", "walk", "pagination", "editor", "cold", "assembly"];
const focusedSteps = {
  fresh: ["Keyboard frame slider reached the first and last imported photos and their adjacent photos", "Reconstructed, saved and downloaded the current sample archive"],
  estimate: ["Reopened saved reconstruction", "Started, cancelled, retried and cancelled camera estimation while retaining the existing reconstruction"],
  walk: ["Reopened saved reconstruction", "Arrow keys moved focus between adjacent photos and Space opened the focused photo", "Hovered without changing selection, then selected and reopened all 24 shots", "Every selected shot exposes a camera position edit control"],
  pagination: ["Both gallery pages loaded their own distinct image previews", "Initialized, edited and cleared an unplaced camera directly in Frames, then verified Undo", "Imported 26 shots and retained the selected photo on the second gallery page", "Excluded and included a gallery photo without changing the selected shot"],
  editor: ["Reopened saved reconstruction", "Keyboard selection and return to the same photo", "Four camera and photo visibility combinations", "Multiple independently identified photo planes with camera outlines hidden"],
  cold: ["Reopened saved reconstruction", "Four independent camera and photo visibility combinations in Viewer", "Several distinct 3D images in a fresh Viewer", "Selected Viewer camera images match labelled figure originals", "Viewer camera navigation uses momentary buttons with keyboard support"],
  assembly: ["Editor shares four definitions across thirteen occurrences and switches geometry independently", "Editor exported current assembly as GLB with four definitions and thirteen occurrences", "A portable backup reopened the same shared assembly in a fresh Editor and Viewer"],
};

/** 🪪️ Validates each authenticated focused journey and its exact source archive. */
export function validateFocusedEvidenceV1(report, { group, audit, origin, archiveSha256 }) {
  const required = focusedSteps[group], core = report?.core, route = core?.browserRoute;
  if (!required || report?.origin !== origin || report?.browser !== "chromium" || report?.failure || !Array.isArray(report?.errors) || report.errors.length !== 0 ||
      core?.candidateReceiptSha256 !== audit.candidateReceiptSha256 || core?.runtimeManifestSha256 !== audit.runtimeManifestSha256 || core?.sha256 !== audit.core.sha256 ||
      route?.sha256 !== audit.core.sha256 || route?.bytes !== audit.core.bytes || route?.split !== (audit.core.format === "split-gzip") || route?.contentType !== "application/octet-stream") throw Error(`Focused ${group} is not authenticated to the pinned site`);
  if (!Array.isArray(report.steps) || required.some(step => !report.steps.includes(step))) throw Error(`Focused ${group} evidence is incomplete`);
  if (group === "assembly" && (!["Editor picked and highlighted remodeling-instance:", "Viewer picked and highlighted remodeling-instance:"].every(prefix => report.steps.some(step => typeof step === "string" && step.startsWith(prefix) && step.length > prefix.length)))) throw Error("Assembly selection evidence is incomplete");
  if (group === "fresh" && (report.mode !== "sample gallery" || report.archiveSha256 !== archiveSha256)) throw Error("Fresh reconstruction archive is not bound to its report");
  if ((["estimate", "walk", "editor", "cold"].includes(group)) && (report.mode !== "reconstructed model" || report.inputArchiveSha256 !== archiveSha256)) throw Error(`Focused ${group} did not use the fresh archive`);
  if (group === "pagination" && (report.mode !== "sample gallery" || report.inputArchiveSha256 !== undefined)) throw Error("Pagination must import its own 26 pictures");
  if (group === "editor" && (!Array.isArray(report.photoPlanes) || report.photoPlanes.length < 2 || report.photoPlanes.length > 8 ||
      new Set(report.photoPlanes).size !== report.photoPlanes.length || report.photoPlanes.some(id => typeof id !== "string" || !id.endsWith("#picture")))) throw Error("Editor photo-plane evidence is incomplete");
  if (group === "cold") {
    const planes = report.coldViewerPhotoPlanes;
    const { minimum, maximum, instanceSuffix, meshPrefix } = multiPhotoPlanes;
    if (!Array.isArray(planes) || planes.length < minimum || planes.length > maximum ||
        report.coldViewerDistinctPayloads !== planes.length ||
        planes.some(plane => typeof plane?.id !== "string" || plane.id.length <= instanceSuffix.length ||
          !plane.id.endsWith(instanceSuffix) || plane.meshId !== meshPrefix + plane.id.slice(0, -instanceSuffix.length)) ||
        new Set(planes.map(plane => plane.id)).size !== planes.length) throw Error("Cold Viewer photo-plane evidence is incomplete");
    const pixels = report.coldViewerCapturePixels;
    if (!Array.isArray(pixels) || pixels.length !== 3 || new Set(pixels.map(row => row?.frame)).size !== 3 || pixels.some(row => !Number.isInteger(row?.frame) || row.frame < 0 || row.frame >= 24 || row.camera !== `cam-${row.frame}#picture` || row.textureFile !== `viewer-frame-${row.frame}.png` || !sha256.test(row.textureSha256 ?? "") || !sha256.test(row.originalSha256 ?? "") || !Number.isFinite(row.meanAbsoluteError) || row.meanAbsoluteError < 0 || row.meanAbsoluteError >= 5)) throw Error("Cold Viewer original-pixel evidence is incomplete");
  }
}

async function focusedArtifact(directory, name, signal) {
  if (typeof name !== "string" || !name || name !== basename(name) || name === "." || name === ".." || name.includes("\\")) throw Error("Focused artifact name is invalid");
  const path = resolve(directory, name);
  if (await realpath(path) !== path) throw Error("Focused artifact is redirected");
  signal?.throwIfAborted();
  return path;
}

async function readFocusedEvidence(directory, hashes, audit, origin, signal) {
  if (!hashes || Object.keys(hashes).length !== focusedGroups.length || focusedGroups.some(group => !sha256.test(hashes[group] ?? ""))) throw Error("Focused browser verification roster is incomplete");
  const reports = {};
  for (const group of focusedGroups) {
    const bytes = await readFile(join(directory, group, "report.json"), { signal });
    if (fingerprint(bytes) !== hashes[group]) throw Error(`Focused report changed: ${group}`);
    reports[group] = JSON.parse(bytes.toString("utf8"));
  }
  const freshDir = resolve(directory, "fresh");
  const archiveName = basename(reports.fresh.archive ?? "");
  if (reports.fresh.archive !== join(freshDir, archiveName)) throw Error("Fresh archive path is outside its witness directory");
  const archive = await focusedArtifact(freshDir, archiveName, signal);
  const archiveSha256 = await focusedFileSha256V1(archive, signal);
  for (const group of focusedGroups) validateFocusedEvidenceV1(reports[group], { group, audit, origin, archiveSha256 });
  const samples = join(resolve(import.meta.dir, "../../../../../../.."), "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples");
  const manifest = JSON.parse(await readFile(join(samples, "🔣️.json"), { signal }));
  const originals = manifest.samples?.find(sample => sample.id === "figure-photos" && sample.action === "importFrames")?.files;
  if (!Array.isArray(originals) || originals.length !== 24) throw Error("Cold Viewer original manifest changed");
  for (const row of reports.cold.coldViewerCapturePixels) {
    const texture = await focusedArtifact(resolve(directory, "cold"), row.textureFile, signal);
    const original = await focusedArtifact(join(samples, "🖼️assets"), originals[row.frame]?.path, signal);
    if (await focusedFileSha256V1(texture, signal) !== row.textureSha256 || await focusedFileSha256V1(original, signal) !== row.originalSha256) throw Error("Cold Viewer texture or original changed after verification");
  }
  const assemblyDir = resolve(directory, "assembly");
  const glb = await focusedArtifact(assemblyDir, "current-assembly.glb", signal);
  const backup = await focusedArtifact(assemblyDir, reports.assembly.backup, signal);
  if (!sha256.test(reports.assembly.glbSha256 ?? "") || !sha256.test(reports.assembly.backupSha256 ?? "") || await focusedFileSha256V1(glb, signal) !== reports.assembly.glbSha256 || await focusedFileSha256V1(backup, signal) !== reports.assembly.backupSha256) throw Error("Assembly artifacts changed after verification");
  const bytes = await readFile(glb, { signal });
  if (bytes.length < 20 || bytes.toString("ascii", 0, 4) !== "glTF" || bytes.readUInt32LE(4) !== 2 || bytes.readUInt32LE(8) !== bytes.length || bytes.toString("ascii",16,20) !== "JSON") throw Error("Assembly GLB header is invalid");
  const length = bytes.readUInt32LE(12); if (length > bytes.length - 20) throw Error("Assembly GLB JSON is truncated");
  const scene = JSON.parse(bytes.toString("utf8",20,20+length));
  if (!Array.isArray(scene.nodes) || scene.nodes.filter(node => Number.isInteger(node.mesh)).length !== 13 || !Array.isArray(scene.meshes) || scene.meshes.length !== 4) throw Error("Assembly GLB occurrence evidence is invalid");
  return { reports, archive, archiveSha256 };
}

async function readPhotoDropEvidence(directory, origin, signal, expected) {
  const path = await focusedArtifact(resolve(directory, "browser-photo-drop"), "results.json", signal);
  const bytes = await readFile(path, { signal });
  const digest = fingerprint(bytes);
  if (expected !== undefined && digest !== expected) throw Error("Browser photo drop report changed");
  const report = JSON.parse(bytes.toString("utf8"));
  const cases = Array.isArray(report?.results) ? report.results.filter(row => row?.id === "photos-drop-fixture") : [];
  if (report?.base !== origin || cases.length !== 1 || cases[0].status !== "pass") throw Error("Frames photo drop evidence is incomplete");
  return digest;
}

/** 📦️ Verifies the public preparation report against the exact saved portable archive. */
async function readLargePreparationV1(directory, gridSha256, signal) {
  const [reportBytes, archive] = await Promise.all([
    readFile(join(directory, "large-prepare", "report.json"), { signal }),
    readFile(join(directory, "large-prepare", "large-composite.semio-archive"), { signal }),
  ]);
  const proof = JSON.parse(reportBytes.toString("utf8")).steps?.find(row => row.id === "shell-large-archive-prepare" && row.status === "passed")?.details;
  const repo = resolve(import.meta.dir, "../../../../../../..");
  const sampleRoot = join(repo, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples");
  const manifest = JSON.parse(await readFile(join(sampleRoot, "🔣️.json"), { signal }));
  const sample = manifest.samples.find(row => row.action === "importFrames" && row.enabled !== false);
  if (sample?.files?.length !== 24) throw Error("The controlled photo sample changed");
  const orbit = join(repo, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🖼️assets");
  const paths = [...sample.files.map(file => join(sampleRoot, "🖼️assets", file.path)),
    ...Array.from({ length: 12 }, (_, index) => join(orbit, "🎞️frame-" + String(index).padStart(2, "0") + ".png"))];
  const pictures = await Promise.all(paths.map(async path => fingerprint(await readFile(path, { signal }))));
  if (!proof || proof.gridSha256 !== gridSha256 || !Array.isArray(proof.pictureSha256) || proof.pictureSha256.length !== 36 ||
      new Set(proof.pictureSha256).size !== 36 || !proof.pictureSha256.every(hash => sha256.test(hash)) ||
      JSON.stringify(proof.pictureSha256) !== JSON.stringify(pictures) ||
      proof.before?.photos !== 36 || !proof.before?.results?.[0]?.includes("250000 vertices, 498002 triangles") ||
      proof.portableBytes !== archive.length || proof.canonicalBytes !== largePortableExtentV1(archive) ||
      proof.sha256 !== fingerprint(archive) || proof.canonicalSha256 !== fingerprint(archive.subarray(16, 16 + proof.canonicalBytes)) ||
      JSON.stringify(proof.nativeRoot) !== JSON.stringify(nativeArchiveIdentityV1(archive))) {
    throw Error("Generated large archive does not match the authenticated preparation");
  }
  return { sha256: proof.canonicalSha256, portableSha256: proof.sha256, bytes: proof.canonicalBytes, photos: 36, vertices: 250000, triangles: 498002 };
}

/** 🚦️ Reads a complete exact browser verification before a Pages promotion can be planned. */
export async function readRemodelBrowserEvidenceV1(directory, receiptSha256, expectedCoreSha256, signal) {
  const [auditBytes, markerBytes, gridBytes, largeGridBytes] = await Promise.all([
    readFile(join(directory, "site-audit.json"), { signal }),
    readFile(join(directory, "browser-journeys-passed.json"), { signal }),
    readFile(join(directory, "grid.glb"), { signal }),
    readFile(join(directory, "large-grid.glb"), { signal }),
  ]);
  const audit = parseAuthoredSiteAuditV1(JSON.parse(auditBytes.toString("utf8")), expectedCoreSha256);
  const marker = JSON.parse(markerBytes.toString("utf8"));
  if (marker?.version !== 1 || marker.candidateReceiptSha256 !== receiptSha256 || audit.candidateReceiptSha256 !== receiptSha256 ||
      marker.coreSha256 !== expectedCoreSha256 || marker.auditSha256 !== fingerprint(auditBytes) || marker.gridSha256 !== fingerprint(gridBytes) || marker.largeGridSha256 !== fingerprint(largeGridBytes)) {
    throw Error("Browser verification does not match the candidate receipt, native core and site audit");
  }
  if (!sha256.test(marker.photoDropSha256 ?? "")) throw Error("Browser photo drop evidence is missing");
  const required = remodelBrowserGroupsV1(audit.core.format);
  const journeys = marker.browserJourneys;
  if (!journeys || Object.keys(journeys).length !== required.length || required.some(([group]) => !sha256.test(journeys[group] ?? ""))) {
    throw Error("Browser verification group roster is incomplete or invalid");
  }
  const largeReceipt = await readLargePreparationV1(directory, marker.largeGridSha256, signal);
  let origin;
  for (const [group, browser, selection] of required) {
    const bytes = await readFile(join(directory, group, "report.json"), { signal });
    if (fingerprint(bytes) !== journeys[group]) throw Error(`Browser verification report changed: ${group}`);
    const report = JSON.parse(bytes.toString("utf8"));
    if (origin === undefined) {
      const url = new URL(report.url);
      if (url.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(url.hostname) || url.pathname !== "/" || url.search || url.hash || url.username || url.password) {
        throw Error("Browser verification report does not name its loopback candidate origin");
      }
      origin = url.href;
    }
    validateJourneyEvidenceV1(report, { audit, origin, browser, steps: selection.split(","), largeReceipt });
  }
  await readPhotoDropEvidence(directory, origin, signal, marker.photoDropSha256);
  await readFocusedEvidence(directory, marker.focusedJourneys, audit, origin, signal);
  return audit;
}

function contains(directory, file) {
  const path = relative(directory, file);
  return path !== ".." && !path.startsWith(`..${sep}`) && !isAbsolute(path);
}

async function verify(candidatePath, receipt, nativeCorePath) {
  const expected = process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256;
  if (!candidatePath || !nativeCorePath || !sha256.test(receipt ?? "") || !sha256.test(expected ?? "")) {
    throw Error("Provide <candidate> <receipt-sha256> <authenticated-native-core> and SEMIO_REMODEL_EXPECTED_CORE_SHA256");
  }
  const [candidate, nativeCore, generated] = await Promise.all([
    realpath(candidatePath), realpath(nativeCorePath), realpath(join(import.meta.dir, "🗑️generated")),
  ]);
  if (contains(candidate, generated) || contains(candidate, nativeCore)) throw Error("Candidate, verification output and independent core must have separate custody");
  const { auditLocalSiteV1, inspectLocalSiteV1 } = await import("./📜️audit-remodel-local-site.ts");
  const { audit, files } = await inspectLocalSiteV1(candidate, receipt, nativeCore);
  if (audit.core.sha256 !== expected) throw Error("Audited core differs from the independent expected digest");
  const output = await mkdtemp(join(generated, "v-"));
  const auditPath = join(output, "site-audit.json");
  const auditBytes = JSON.stringify(audit, null, 2) + "\n";
  await writeFile(auditPath, auditBytes, { flag: "wx" });
  console.log(`VERIFICATION_OUTPUT ${output}`);
  const grid = join(output, "grid.glb");
  const generatedGrid = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "🐍️large-grid.mjs"), grid, "normal"], { stdio: ["ignore", "inherit", "inherit"] });
  if (await generatedGrid.exited !== 0) throw Error("Could not generate the authored verification grid");
  const gridSha256 = fingerprint(await readFile(grid));
  const largeGrid = join(output, "large-grid.glb");
  const generatedLargeGrid = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "🐍️large-grid.mjs"), largeGrid], { stdio: ["ignore", "inherit", "inherit"] });
  if (await generatedLargeGrid.exited !== 0) throw Error("Could not generate the large archive grid");
  const largeGridSha256 = fingerprint(await readFile(largeGrid));
  const environment = { ...remodelBrowserRunEnvironmentV1(process.env, grid), SEMIO_REMODEL_LARGE_GRID: largeGrid,
    SEMIO_REMODEL_LARGE_RECEIPT: join(output, "large-prepare", "report.json") };
  const control = new AbortController();
  let running;
  const server = servePagesV1(candidate, 0, { files, fault: error => {
    if (control.signal.aborted) return;
    control.abort(error);
    running?.kill();
  } });
  const origin = server.url.href;
  const evidence = {};
  let largeReceipt;
  const failures = [];
  const systemFirefox = "/Applications/Firefox.app/Contents/MacOS/firefox";
  const bidiFirefox = process.env.SEMIO_REMODEL_FIREFOX_EXECUTABLE ||
    (process.platform === "darwin" && existsSync(systemFirefox) ? systemFirefox : undefined);
  const interrupt = () => {
    control.abort(new Error("Browser verification cancelled"));
    running?.kill();
  };
  process.on("SIGINT", interrupt);
  process.on("SIGTERM", interrupt);
  try {
    const dropOutput = join(output, "browser-photo-drop");
    let photoDropSha256;
    console.log("Verifying the Frames photo drop in Chromium");
    running = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--",
      join(import.meta.dir, "📜️ship-qa.mjs"), origin, dropOutput, "--only=photos-drop-fixture",
    ], { stdio: ["ignore", "inherit", "inherit"], env: environment });
    try {
      const status = await running.exited;
      control.signal.throwIfAborted();
      if (status !== 0) throw Error(`journey exited with status ${status}`);
      photoDropSha256 = await readPhotoDropEvidence(output, origin, control.signal);
    } catch (error) {
      control.signal.throwIfAborted();
      failures.push("browser-photo-drop");
      console.error(`browser-photo-drop: ${error.message}`);
    } finally { running = undefined; }
    const focusedJourneys = {};
    let archive, archiveSha256;
    for (const group of focusedGroups) {
      control.signal.throwIfAborted();
      if (["estimate", "walk", "editor", "cold"].includes(group) && !archive) { failures.push(group); continue; }
      const directory = join(output, group); await mkdir(directory);
      console.log("Verifying " + group + " in Chromium");
      const runner = group === "assembly"
        ? [join(import.meta.dir, "🧪️assembly-interaction.mjs"), origin, directory]
        : [join(import.meta.dir, "📜️shot-workspace.mjs"), origin, directory, ...(["fresh", "pagination"].includes(group) ? [] : [archive]), "--wait-ready", ...({ fresh: ["--save-fresh-reconstruction"], estimate: ["--estimate-from-frames"], walk: ["--walk-gallery"], pagination: ["--paginate-gallery", "--pose-mode", "--gallery-previews"], editor: ["--multi-photos"], cold: ["--cold-viewer-previews"] }[group])];
      running = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...runner], { stdio: ["ignore", "inherit", "inherit"], env: { ...environment, SEMIO_REMODEL_VERIFICATION_AUDIT: auditPath } });
      try {
        const status = await running.exited; control.signal.throwIfAborted();
        if (status !== 0) throw Error(`journey exited with status ${status}`);
        const bytes = await readFile(join(directory, "report.json")); const report = JSON.parse(bytes.toString("utf8"));
        if (group === "fresh") {
          const name = basename(report.archive ?? "");
          if (report.archive !== join(resolve(directory), name)) throw Error("fresh archive path is outside its witness directory");
          archive = await focusedArtifact(resolve(directory), name, control.signal);
          archiveSha256 = await focusedFileSha256V1(archive, control.signal);
        }
        validateFocusedEvidenceV1(report, { group, audit, origin, archiveSha256 });
        focusedJourneys[group] = fingerprint(bytes);
      } catch (error) {
        control.signal.throwIfAborted(); if (group === "fresh") { archive = undefined; archiveSha256 = undefined; }
        failures.push(group); console.error(`${group}: ${error.message}`);
      } finally { running = undefined; }
    }
    for (const [group, browser, selection, args = []] of remodelBrowserGroupsV1(audit.core.format)) {
      control.signal.throwIfAborted();
      const directory = join(output, group);
      await mkdir(directory);
      console.log("Verifying " + group + " in " + browser);
      const runner = browser === "firefox" && bidiFirefox
        ? [join(import.meta.dir, "🧪️firefox-smoke.mjs"), bidiFirefox, origin, directory, "0", auditPath]
        : [
          join(import.meta.dir, "🧪️remodel-live-journey", "📜️journey.mjs"),
          "--url", origin, "--keep-server", "--authored-site-audit", auditPath,
          "--browser", browser, "--steps", selection, "--out", directory, ...args,
        ];
      running = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...runner], {
        stdio: ["ignore", "inherit", "inherit"],
        env: environment,
      });
      try {
        const status = await running.exited;
        control.signal.throwIfAborted();
        if (status !== 0) throw Error(`journey exited with status ${status}`);
        const bytes = await readFile(join(directory, "report.json"));
        const report = JSON.parse(bytes.toString("utf8"));
        validateJourneyEvidenceV1(report, { audit, origin, browser, steps: selection.split(","), largeReceipt });
        if (group === "large-prepare") largeReceipt = await readLargePreparationV1(output, largeGridSha256, control.signal);
        evidence[group] = fingerprint(bytes);
      } catch (error) {
        control.signal.throwIfAborted();
        failures.push(group);
        console.error(`${group}: ${error.message}`);
      } finally {
        running = undefined;
      }
    }
    if (failures.length) throw Error(`Authored site browser verification failed: ${failures.join(", ")}`);
    await readPhotoDropEvidence(output, origin, control.signal, photoDropSha256);
    await readFocusedEvidence(output, focusedJourneys, audit, origin, control.signal);
    const rechecked = await auditLocalSiteV1(candidate, receipt, nativeCore);
    control.signal.throwIfAborted();
    if (JSON.stringify(rechecked, null, 2) + "\n" !== auditBytes || fingerprint(await readFile(grid)) !== gridSha256 || fingerprint(await readFile(largeGrid)) !== largeGridSha256) throw Error("Candidate or grid fixture changed during the browser run");
    const record = {
      version: 1, candidateReceiptSha256: receipt, coreSha256: expected,
      auditSha256: fingerprint(auditBytes), gridSha256, largeGridSha256, photoDropSha256, browserJourneys: evidence, focusedJourneys,
    };
    await writeFile(join(output, "browser-journeys-passed.json"), JSON.stringify(record, null, 2) + "\n", { flag: "wx" });
  } finally {
    process.off("SIGTERM", interrupt);
    process.off("SIGINT", interrupt);
    await server.stop(true);
  }
}

/** 🖼️ Binds the saved 3D preview shown before reload to the one on the same saved row afterward. */
export function sameSavedThumbnailV1(before, after) {
  const valid = value => value && [value.width, value.height].every(size => Number.isInteger(size) && size >= 32 && size <= 256) &&
    Number.isInteger(value.bytes) && value.bytes >= 33 && value.bytes <= 1024 * 1024 && typeof value.sha256 === "string" && sha256.test(value.sha256);
  return Boolean(valid(before) && valid(after) && before.sha256 === after.sha256 && before.width === after.width &&
    before.height === after.height && before.bytes === after.bytes);
}

if (import.meta.main) await verify(...process.argv.slice(2));
