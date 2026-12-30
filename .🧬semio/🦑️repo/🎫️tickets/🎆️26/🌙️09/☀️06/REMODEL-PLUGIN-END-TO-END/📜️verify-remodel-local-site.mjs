import { sameReconstructionWitnessV1 } from "./🧪️remodel-live-journey/📜️reconstruction-witness.mjs";
/** 🧭️ Verifies Remodel browser journeys against a pinned authored Pages site and optimized core. */
import { completeNativeCopyRootsV1 } from "./🧪️remodel-live-journey/📜️copy-witness.mjs";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import { servePagesV1 } from "./📜️pages-server.mjs";
import { parseAuthoredSiteAuditV1 } from "./🧪️remodel-live-journey/📜️authored-site-pins.mjs";
import { completeLocalRecoveryV1 } from "./🧪️remodel-live-journey/📜️local-recovery.mjs";
import largeArchive from "./🧪️remodel-live-journey/🧫️large-archive.json" with { type: "json" };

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
export function validateJourneyEvidenceV1(report, { audit, origin, browser, steps }) {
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
  if (steps.includes("shell-large-archive-copy")) {
    const proof = rows?.find(row => row.id === "shell-large-archive-copy")?.details;
    if (proof?.fixtureSha256 !== largeArchive.sha256 || proof.before?.photos !== largeArchive.photos ||
        !proof.before?.results?.[0]?.includes(largeArchive.vertices + " vertices, " + largeArchive.triangles + " triangles") ||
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

/** 📦️ Reads a complete exact browser verification before a Pages promotion can be planned. */
export async function readRemodelBrowserEvidenceV1(directory, receiptSha256, expectedCoreSha256, signal) {
  const [auditBytes, markerBytes, gridBytes] = await Promise.all([
    readFile(join(directory, "site-audit.json"), { signal }),
    readFile(join(directory, "browser-journeys-passed.json"), { signal }),
    readFile(join(directory, "grid.glb"), { signal }),
  ]);
  const audit = parseAuthoredSiteAuditV1(JSON.parse(auditBytes.toString("utf8")), expectedCoreSha256);
  const marker = JSON.parse(markerBytes.toString("utf8"));
  if (marker?.version !== 1 || marker.candidateReceiptSha256 !== receiptSha256 || audit.candidateReceiptSha256 !== receiptSha256 ||
      marker.coreSha256 !== expectedCoreSha256 || marker.auditSha256 !== fingerprint(auditBytes) || marker.gridSha256 !== fingerprint(gridBytes)) {
    throw Error("Browser verification does not match the candidate receipt, native core and site audit");
  }
  const required = remodelBrowserGroupsV1(audit.core.format);
  const journeys = marker.browserJourneys;
  if (!journeys || Object.keys(journeys).length !== required.length || required.some(([group]) => !sha256.test(journeys[group] ?? ""))) {
    throw Error("Browser verification group roster is incomplete or invalid");
  }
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
    validateJourneyEvidenceV1(report, { audit, origin, browser, steps: selection.split(",") });
  }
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
  const generatedGrid = Bun.spawn(["repo", "tools", "exec", "--light", "python", "--", "-I", join(import.meta.dir, "🐍️export-grid-fixture.py"), grid], { stdio: ["ignore", "inherit", "inherit"] });
  if (await generatedGrid.exited !== 0) throw Error("Could not generate the authored verification grid");
  const gridSha256 = fingerprint(await readFile(grid));
  const environment = remodelBrowserRunEnvironmentV1(process.env, grid);
  const control = new AbortController();
  let running;
  const server = servePagesV1(candidate, 0, { files, fault: error => {
    if (control.signal.aborted) return;
    control.abort(error);
    running?.kill();
  } });
  const origin = server.url.href;
  const evidence = {};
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
    for (const [group, browser, selection, args = []] of remodelBrowserGroupsV1(audit.core.format)) {
      control.signal.throwIfAborted();
      const directory = join(output, group);
      await mkdir(directory);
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
        validateJourneyEvidenceV1(JSON.parse(bytes.toString("utf8")), { audit, origin, browser, steps: selection.split(",") });
        evidence[group] = fingerprint(bytes);
      } catch (error) {
        control.signal.throwIfAborted();
        failures.push(group);
        console.error(`${group}: ${error.message}`);
      } finally {
        running = undefined;
      }
    }
    if (failures.length) throw Error(`Authored site browser groups failed: ${failures.join(", ")}`);
    const rechecked = await auditLocalSiteV1(candidate, receipt, nativeCore);
    control.signal.throwIfAborted();
    if (JSON.stringify(rechecked, null, 2) + "\n" !== auditBytes || fingerprint(await readFile(grid)) !== gridSha256) throw Error("Candidate or grid fixture changed during the browser run");
    const record = {
      version: 1, candidateReceiptSha256: receipt, coreSha256: expected,
      auditSha256: fingerprint(auditBytes), gridSha256, browserJourneys: evidence,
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
