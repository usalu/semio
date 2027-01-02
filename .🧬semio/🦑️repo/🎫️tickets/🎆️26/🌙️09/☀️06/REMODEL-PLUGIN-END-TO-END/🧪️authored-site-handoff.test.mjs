import { afterEach, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readRemodelBrowserEvidenceV1, remodelBrowserGroupsV1, remodelBrowserRunEnvironmentV1 } from "./📜️verify-remodel-local-site.mjs";
import fixture from "./🧫️authored-site-handoff.json" with { type: "json" };
import gallery from "./🧫️gallery-acceptance.json" with { type: "json" };
import roots from "./🧪️remodel-live-journey/🧫️copy-native-roots.json" with { type: "json" };

const directories = [];
afterEach(async () => { for (const root of directories.splice(0)) await rm(root, { recursive: true, force: true }); });
const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const put = async (path, value) => {
  const bytes = JSON.stringify(value) + "\n";
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, bytes);
  return hash(bytes);
};

async function caseFiles({ candidatePin, runtimePin } = {}) {
  const root = await mkdtemp(fileURLToPath(new URL("🗑️generated/handoff-", import.meta.url)));
  directories.push(root);
  const pin = candidatePin ?? hash("authored-receipt"), core = hash("independent-optimized-core");
  const audit = { candidateReceiptSha256: pin, runtimeManifestSha256: runtimePin ?? hash("authored-runtime"), core: { path: "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin", format: fixture.format, bytes: fixture.bytes, sha256: core, recoveryPath: fixture.recoveryPart } };
  const grid = "synthetic report fixture";
  await writeFile(join(root, "grid.glb"), grid);
  const marker = { version: 1, candidateReceiptSha256: pin, coreSha256: core, auditSha256: await put(join(root, "site-audit.json"), audit), gridSha256: hash(grid), browserJourneys: {} };
  const photoDropPath = join(root, "browser-photo-drop", "results.json");
  const photoDrop = { base: fixture.origin, results: [{ id: "photos-drop-fixture", status: "pass" }] };
  marker.photoDropSha256 = await put(photoDropPath, photoDrop);
  const largeGrid = "synthetic large grid";
  await writeFile(join(root, "large-grid.glb"), largeGrid);
  marker.largeGridSha256 = hash(largeGrid);
  const canonical = Buffer.from(encodeDocumentArchiveBytes({ parent_pack: new Uint8Array(8388609), parent_spr: Buffer.from(roots.archives[0].spr, "hex"), members: [] }));
  const prefix = Buffer.alloc(16); prefix.write("SEMIOAP1"); prefix.writeBigUInt64BE(BigInt(canonical.length), 8);
  const portable = Buffer.concat([prefix, canonical]);
  await mkdir(join(root, "large-prepare"), { recursive: true });
  await writeFile(join(root, "large-prepare", "large-composite.semio-archive"), portable);
  const repo = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
  const samplesRoot = join(repo, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets");
  const orbitRoot = join(repo, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🖼️assets");
  const picturePaths = [...Array.from({ length: 24 }, (_, i) => join(samplesRoot, "figure-" + String(i).padStart(2, "0") + ".jpg")),
    ...Array.from({ length: 12 }, (_, i) => join(orbitRoot, "🎞️frame-" + String(i).padStart(2, "0") + ".png"))];
  const pictureSha256 = await Promise.all(picturePaths.map(async path => hash(await readFile(path))));
  const archive = { sha256: hash(canonical), portableSha256: hash(portable), bytes: canonical.length, photos: 36, vertices: 250000, triangles: 498002 };
  const before = { photos: 36, results: ["250000 vertices, 498002 triangles"] };
  const preparation = { sha256: hash(portable), canonicalSha256: archive.sha256, canonicalBytes: archive.bytes, portableBytes: portable.length,
    nativeRoot: { id: "donor-source", schema: "remodeling.scene" }, gridSha256: marker.largeGridSha256, pictureSha256, before };
  const reconstructionWitness = { vertices: 3, triangles: 1, textures: 1, geometrySha256: hash("synthetic triangle geometry") };
  const thumbnail = { width: 256, height: 256, bytes: 42, sha256: hash("synthetic 3D preview") };
  const reports = new Map();
  for (const [group, browser, selection] of remodelBrowserGroupsV1(fixture.format)) {
    const steps = selection.split(",").map(id => {
      const reopened = { route: "both", before: {}, reloaded: { cover: true, ms: 3100 }, listed: { cover: true, ms: 3600 } };
      if (id === "shell-large-archive-prepare") return { id, status: "passed", details: preparation };
      if (id === "shell-large-archive") return { id, status: "passed", details: { archiveSha256: archive.sha256, portableSha256: archive.portableSha256, archiveBytes: archive.bytes, before, reloaded: { cover: true, ms: 3100 } } };
      if (id === "shell-reopen-hidden") return { id, status: "passed", details: { finished: reopened, photos: reopened } };
      if (["shell-reopen-finished", "shell-reopen-finished-german", "shell-reopen-glb", "shell-reopen-photos"].includes(id)) return { id, status: "passed", details: reopened };
      if (id === "shell-library-duplicate") return { id, status: "passed", details: { reopenedPhotos: 3, identities: { original: "one", copy: "two" }, nativeRoots: { original: "root-one", copy: "root-two", retained: "root-one", schema: "remodeling.scene" } } };
      if (id === "shell-export-grid") return { id, status: "passed", details: { vertices: 80320, triangles: 159500 } };
      if (id === "export-mesh") return { id, status: "passed", details: { witness: { ...reconstructionWitness } } };
      if (id === "document") return { id, status: "passed", details: { importedExport: { ...reconstructionWitness } } };
      if (id === "shell-reopen-reconstruction") return { id, status: "passed", details: { ...reopened, before: { photos: 36 }, reloadedExport: { ...reconstructionWitness }, listedExport: { ...reconstructionWitness }, beforeThumbnail: { ...thumbnail }, listedThumbnail: { ...thumbnail } } };
      if (id.startsWith("authored-download-")) {
        const mode = id.slice("authored-download-".length);
        return { id, status: "passed", details: { target: { kind: "split", path: fixture.recoveryPart }, mode, locale: mode === "500" ? "en-US" : "de-DE", hits: 1, recovered: true, message: fixture.recoveryMessage[mode] } };
      }
      return { id, status: "passed" };
    });
    const copy = steps.find(row => row.id === "shell-large-archive-copy");
    if (copy) {
      const before = { photos: archive.photos, results: [`${archive.vertices} vertices, ${archive.triangles} triangles`] };
      copy.details = { fixtureSha256: archive.sha256, portableSha256: archive.portableSha256, canonicalBytes: 8388609, identities: { original: "first", copy: "second" }, nativeRoots: { original: "root-first", copy: "root-second", retained: "root-first", schema: "remodeling.scene" }, before, copied: before, retained: before };
    }
    reports.set(group, { passed: true, browser, url: fixture.origin, steps, core: { candidateReceiptSha256: pin, runtimeManifestSha256: audit.runtimeManifestSha256, sha256: core, browserRoute: { sha256: core, bytes: fixture.bytes, split: true, contentType: "application/octet-stream" } } });
  }
  const focusedCore = { candidateReceiptSha256: pin, runtimeManifestSha256: audit.runtimeManifestSha256, sha256: core, browserRoute: { sha256: core, bytes: fixture.bytes, split: true, contentType: "application/octet-stream" } };
  const focusedArchive = join(root, "fresh", "sample.semio"); await mkdir(dirname(focusedArchive), { recursive: true }); await writeFile(focusedArchive, "fresh archive");
  const archiveSha256 = hash("fresh archive");
  const glbJson = Buffer.from(JSON.stringify({ nodes: Array.from({length:13},()=>({mesh:0})), meshes: [{},{},{},{}] }));
  const padded = Buffer.alloc(Math.ceil(glbJson.length / 4) * 4, 32); glbJson.copy(padded);
  const glb = Buffer.alloc(20 + padded.length); glb.write("glTF"); glb.writeUInt32LE(2,4); glb.writeUInt32LE(glb.length,8); glb.writeUInt32LE(padded.length,12); glb.write("JSON",16); padded.copy(glb,20);
  await mkdir(join(root, "assembly"), { recursive: true }); await writeFile(join(root, "assembly", "current-assembly.glb"), glb); await writeFile(join(root, "assembly", "backup.semio"), "assembly backup");
  const samples = join(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../.."), "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets");
  await mkdir(join(root, "cold"), { recursive: true });
  const pixels = []; for (const frame of [0,1,2]) {
    const textureFile = `viewer-frame-${frame}.png`, texture = `texture-${frame}`; await writeFile(join(root,"cold",textureFile),texture);
    const original = await readFile(join(samples, `figure-${String(frame).padStart(2,"0")}.jpg`));
    pixels.push({frame,camera:`cam-${frame}#picture`,meanAbsoluteError:1,textureFile,textureSha256:hash(texture),originalSha256:hash(original)});
  }
  const common = { origin: fixture.origin, browser: "chromium", errors: [], core: focusedCore };
  const focused = {
    fresh: {...common,mode:"sample gallery",archive:focusedArchive,archiveSha256,steps:["Keyboard frame slider reached the first and last imported photos and their adjacent photos","Reconstructed, saved and downloaded the current sample archive"]},
    estimate: {...common,mode:"reconstructed model",inputArchiveSha256:archiveSha256,steps:["Reopened saved reconstruction","Started, cancelled, retried and cancelled camera estimation while retaining the existing reconstruction"]},
    cold: {...common,mode:"reconstructed model",inputArchiveSha256:archiveSha256,steps:["Reopened saved reconstruction","Four independent camera and photo visibility combinations in Viewer","Several distinct 3D images in a fresh Viewer","Selected Viewer camera images match labelled figure originals", "Viewer camera navigation uses momentary buttons with keyboard support"],coldViewerPhotoPlanes:[0,1].map(frame=>({id:`cam-${frame}#picture`,meshId:`remodeling-picture-cam-${frame}`})),coldViewerDistinctPayloads:2,coldViewerCapturePixels:pixels},
    walk: {...common,mode:"reconstructed model",inputArchiveSha256:archiveSha256,steps:["Reopened saved reconstruction","Arrow keys moved focus between adjacent photos and Space opened the focused photo","Hovered without changing selection, then selected and reopened all 24 shots","Every selected shot exposes a camera position edit control"]},
    pagination: {...common,mode:"sample gallery",steps:[...gallery.steps]},
    editor: {...common,mode:"reconstructed model",inputArchiveSha256:archiveSha256,photoPlanes:["cam-1#picture","cam-2#picture"],steps:["Reopened saved reconstruction","Keyboard selection and return to the same photo","Four camera and photo visibility combinations","Multiple independently identified photo planes with camera outlines hidden"]},
    assembly: {...common,glbSha256:hash(glb),backup:"backup.semio",backupSha256:hash("assembly backup"),steps:["Editor picked and highlighted remodeling-instance:a","Editor shares four definitions across thirteen occurrences and switches geometry independently","Editor exported current assembly as GLB with four definitions and thirteen occurrences","Viewer picked and highlighted remodeling-instance:b","A portable backup reopened the same shared assembly in a fresh Editor and Viewer"]}
  };
  marker.focusedJourneys = {};
  const writeFocused = async group => { marker.focusedJourneys[group] = await put(join(root, group, "report.json"), focused[group]); };
  for (const group of Object.keys(focused)) await writeFocused(group);
  const writeReport = async group => { marker.browserJourneys[group] = await put(join(root, group, "report.json"), reports.get(group)); };
  const writeMarker = () => put(join(root, "browser-journeys-passed.json"), marker);
  for (const group of reports.keys()) await writeReport(group);
  await writeMarker();
  return { root, pin, core, audit, marker, photoDropPath, photoDrop, reports, focused, writeFocused, writeReport, writeMarker, read: () => readRemodelBrowserEvidenceV1(root, pin, core) };
}

test("the release plan names all required browser groups and both physical recovery formats", () => {
  assert.deepEqual(remodelBrowserGroupsV1("gzip").map(row => row[0]), fixture.groups);
  assert.deepEqual(remodelBrowserGroupsV1("gzip").at(-1)[2].split(","), fixture.directRecovery);
  assert.deepEqual(remodelBrowserGroupsV1("split-gzip").at(-1)[2].split(","), fixture.splitRecovery);
});

test("accepts one complete receipt and rejects an independently different core", async () => {
  const run = await caseFiles();
  assert.deepEqual(await run.read(), run.audit);
  await assert.rejects(readRemodelBrowserEvidenceV1(run.root, run.pin, hash("other core")), /independently verified native core/);
});

test("refuses an omitted browser report or one changed after verification", async () => {
  const run = await caseFiles();
  const saved = run.marker.browserJourneys.firefox;
  delete run.marker.browserJourneys.firefox;
  await run.writeMarker();
  await assert.rejects(run.read(), /group roster/);
  run.marker.browserJourneys.firefox = saved;
  await run.writeMarker();
  await put(join(run.root, "firefox", "report.json"), { passed: true });
  await assert.rejects(run.read(), /report changed: firefox/);
});

test("requires an unchanged passing photo drop report from the candidate origin", async () => {
  const run = await caseFiles();
  const saved = run.marker.photoDropSha256;
  delete run.marker.photoDropSha256;
  await run.writeMarker();
  await assert.rejects(run.read(), /photo drop evidence is missing/);
  run.marker.photoDropSha256 = saved;
  await run.writeMarker();
  run.photoDrop.base = fixture.differentOrigin;
  const changed = await put(run.photoDropPath, run.photoDrop);
  await assert.rejects(run.read(), /photo drop report changed/);
  run.marker.photoDropSha256 = changed;
  await run.writeMarker();
  await assert.rejects(run.read(), /photo drop evidence is incomplete/);
});

test("refuses rehashed mixed origins and missing required localized coverage", async () => {
  const run = await caseFiles(), webkit = run.reports.get("webkit");
  webkit.url = fixture.differentOrigin;
  await run.writeReport("webkit");
  await run.writeMarker();
  await assert.rejects(run.read(), /pinned webkit site/);
  webkit.url = fixture.origin;
  await run.writeReport("webkit");
  const reopen = run.reports.get("webkit-reopen");
  reopen.steps = reopen.steps.filter(row => row.id !== fixture.badStep);
  await run.writeReport("webkit-reopen");
  await run.writeMarker();
  await assert.rejects(run.read(), /incomplete.*shell-reopen-finished-german/);
});


test("the authored CLI requires verified evidence and promotes only into its isolated Pages fixture", async () => {
  const stage = await mkdtemp(fileURLToPath(new URL("🗑️generated/install-", import.meta.url)));
  directories.push(stage);
  const candidate = join(stage, "candidate"), target = join(stage, "remodel.semio-tech.com");
  await mkdir(candidate);
  await mkdir(target);
  const manifest = { version: 1, entries: ["/assets/entry.js"], files: [{
    path: "/🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin", type: "application/octet-stream", encoding: "identity", parts: [{ path: fixture.recoveryPart, bytes: 42 }],
  }] };
  const candidateFiles = { "index.html": "new site", "404.html": "not found", ".nojekyll": "", "semio-site.json": JSON.stringify(manifest) };
  const roster = Object.entries(candidateFiles).map(([path, text]) => ({ path, bytes: Buffer.byteLength(text), sha256: hash(text) }));
  for (const [path, text] of Object.entries(candidateFiles)) await writeFile(join(candidate, path), text);
  const candidatePin = await put(join(candidate, ".semio-site.json"), { version: 1, files: roster });
  const run = await caseFiles({ candidatePin, runtimePin: hash(candidateFiles["semio-site.json"]) });
  const previous = "previous owned site";
  await writeFile(join(target, "CNAME"), "remodel.semio-tech.com\n");
  await writeFile(join(target, "index.html"), previous);
  await writeFile(join(target, "manual.txt"), "retain me");
  await put(join(target, ".semio-site.json"), { version: 1, files: [{ path: "index.html", bytes: Buffer.byteLength(previous), sha256: hash(previous) }] });
  const entry = fileURLToPath(new URL("📜️install-remodel-local-site.ts", import.meta.url));
  const invoke = extra => JSON.parse(execFileSync(process.env.SEMIO_TEST_BUN || "bun", [entry, candidate, candidatePin, run.root, target, ...extra], {
    env: { ...process.env, SEMIO_REMODEL_EXPECTED_CORE_SHA256: run.core }, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"],
  }).split("\n").filter(line => !line.startsWith("Installed ")).join("\n"));
  const marker = {...run.marker};
  run.marker.auditSha256 = hash("different audit");
  await run.writeMarker();
  assert.throws(() => invoke(["--dry-run"]), /verification does not match/);
  Object.assign(run.marker, marker);
  await run.writeMarker();
  const otherPart = fixture.recoveryPart.replace("5a", "6b");
  const recovery = run.reports.get("recovery").steps;
  for (const path of [otherPart, fixture.recoveryPart]) {
    run.audit.core.recoveryPath = path;
    for (const row of recovery) row.details.target.path = path;
    run.marker.auditSha256 = await put(join(run.root, "site-audit.json"), run.audit);
    await run.writeReport("recovery");
    await run.writeMarker();
    if (path === otherPart) assert.throws(() => invoke(["--dry-run"]), /recovery route differs/);
  }
  assert.equal(invoke(["--dry-run"]).dryRun, true);
  assert.equal(await readFile(join(target, "index.html"), "utf8"), previous);
  assert.equal(invoke([]).written, 4);
  assert.equal(await readFile(join(target, "index.html"), "utf8"), candidateFiles["index.html"]);
  assert.equal(await readFile(join(target, "CNAME"), "utf8"), "remodel.semio-tech.com\n");
  assert.equal(await readFile(join(target, "manual.txt"), "utf8"), "retain me");
  assert.equal(invoke([]).written, 0);
});


test("refuses rehashed list-only evidence from a purported successful reopen", async () => {
  const run = await caseFiles();
  const reopen = run.reports.get("reopen").steps.find(row => row.id === "shell-reopen-finished");
  reopen.details.route = "list";
  reopen.details.reloaded = null;
  await run.writeReport("reopen");
  await run.writeMarker();
  await assert.rejects(run.read(), /both saved-document routes/);
});

test("rejects rehashed missing or changed reconstruction export proof", async () => {
  const run = await caseFiles();
  const rows = run.reports.get("reconstruct").steps;
  for (const [id, key] of [["export-mesh", "witness"], ["document", "importedExport"], ["shell-reopen-reconstruction", "reloadedExport"], ["shell-reopen-reconstruction", "listedExport"]]) {
    const details = rows.find(row => row.id === id).details;
    const good = details[key];
    for (const value of [undefined, { ...good, geometrySha256: hash("different triangle") }]) {
      details[key] = value;
      await run.writeReport("reconstruct");
      await run.writeMarker();
      await assert.rejects(run.read(), /Saved reconstruction export evidence/);
    }
    details[key] = good;
  }
});

test("rejects rehashed late or untimed reconstruction reopens", async () => {
  const run = await caseFiles();
  const details = run.reports.get("reconstruct").steps.find(row => row.id === "shell-reopen-reconstruction").details;
  for (const route of ["reloaded", "listed"]) {
    const withinBudget = details[route].ms;
    for (const elapsed of [60001, undefined]) {
      details[route].ms = elapsed;
      await run.writeReport("reconstruct");
      await run.writeMarker();
      await assert.rejects(run.read(), /Saved reconstruction reopen timing/);
    }
    details[route].ms = withinBudget;
  }
});

test("rejects rehashed missing or changed saved thumbnail evidence", async () => {
  const run = await caseFiles();
  const details = run.reports.get("reconstruct").steps.find(row => row.id === "shell-reopen-reconstruction").details;
  for (const key of ["beforeThumbnail", "listedThumbnail"]) {
    const good = details[key];
    for (const value of [undefined, { ...good, sha256: hash("different saved preview") }, { ...good, width: 257 }]) {
      details[key] = value;
      await run.writeReport("reconstruct");
      await run.writeMarker();
      await assert.rejects(run.read(), /Saved reconstruction thumbnail evidence/);
    }
    details[key] = good;
  }
});

test("uses the generated grid and both routes without diagnostic overrides", () => {
  const env = remodelBrowserRunEnvironmentV1({
    SEMIO_REMODEL_OPEN_ROUTE: "list", SEMIO_REMODEL_EXPORT_FIXTURE: "override.glb", SEMIO_REMODEL_IMPORT_OVERLAY: "1",
    SEMIO_BROWSER_FOLDER_ONLY: "1", SEMIO_BROWSER_TRACE_RESIZE: "1", SEMIO_REMODEL_EXPORT_FIXTURE_TEXTURE: "1",
    SEMIO_PLAYGROUND_COPY: "/historical-workspace", SEMIO_REMODEL_DIAGNOSTIC: "unoptimized-transpile-stage",
    SEMIO_REMODEL_IMPORT_DIAGNOSTICS: "1", SEMIO_REMODEL_WHEEL_DIAGNOSTIC: "1", SEMIO_REMODEL_TRACE_RUNTIME: "1",
    SEMIO_BROWSER_RESIZE_RECENT: "200", SEMIO_BROWSER_TRACE_FOLDER: "1",
    SEMIO_REMODEL_EXPECTED_CORE_SHA256: hash("native core"), PLAYWRIGHT_BROWSERS_PATH: "/browser-cache",
  }, "/owned/grid.glb");
  assert.deepEqual(env, {
    SEMIO_REMODEL_OPEN_ROUTE: "both", SEMIO_REMODEL_OPEN_PROBE_MS: "60000", SEMIO_REMODEL_EXPORT_FIXTURE: "/owned/grid.glb",
    SEMIO_REMODEL_EXPECTED_CORE_SHA256: hash("native core"), PLAYWRIGHT_BROWSERS_PATH: "/browser-cache",
  });
});

test("cannot reuse a status-only, wrong-route or wrong-locale recovery report", async () => {
  const run = await caseFiles();
  const recovery = run.reports.get("recovery").steps.find(row => row.id === "authored-download-corrupt");
  const good = recovery.details;
  for (const detail of [
    undefined, { ...good, locale: "en-US" }, { ...good, hits: 0 },
    { ...good, target: { kind: "split", path: fixture.recoveryPart.replace("5a", "6b") } },
  ]) {
    recovery.details = detail;
    await run.writeReport("recovery");
    await run.writeMarker();
    await assert.rejects(run.read(), /recovery evidence/i);
  }
});

test("a grid modified after the browser verification invalidates its receipt", async () => {
  const run = await caseFiles();
  await writeFile(join(run.root, "grid.glb"), "late grid mutation");
  await assert.rejects(run.read(), /verification does not match/);
});

test("refuses missing, changed, or mixed focused journey evidence", async () => {
  const run = await caseFiles(); const saved = run.marker.focusedJourneys.cold;
  delete run.marker.focusedJourneys.cold; await run.writeMarker(); await assert.rejects(run.read(), /Focused browser verification roster/);
  run.marker.focusedJourneys.cold = saved; await run.writeMarker();
  run.focused.cold.coldViewerCapturePixels[0].meanAbsoluteError = 8; await run.writeFocused("cold"); await run.writeMarker(); await assert.rejects(run.read(), /original-pixel/);
  run.focused.cold.coldViewerCapturePixels[0].meanAbsoluteError = 1; await run.writeFocused("cold");
  run.focused.estimate.inputArchiveSha256 = hash("wrong archive"); await run.writeFocused("estimate"); await run.writeMarker(); await assert.rejects(run.read(), /fresh archive/);
});

test("refuses modified focused archives and assembly artifacts", async () => {
  const run = await caseFiles(); await writeFile(join(run.root,"fresh","sample.semio"),"tampered");
  await assert.rejects(run.read(), /archive/);
  await writeFile(join(run.root,"fresh","sample.semio"),"fresh archive");
  await writeFile(join(run.root,"assembly","current-assembly.glb"),"tampered");
  await assert.rejects(run.read(), /Assembly artifacts/);
});

test("refuses redirected fresh archive and rehashed incomplete assembly geometry", async () => {
  const run = await caseFiles(); const archive = run.focused.fresh.archive;
  run.focused.fresh.archive = join(run.root, "escape.semio"); await run.writeFocused("fresh"); await run.writeMarker(); await assert.rejects(run.read(), /outside its witness/);
  run.focused.fresh.archive = archive; await run.writeFocused("fresh");
  const json = Buffer.from(JSON.stringify({nodes:Array.from({length:12},()=>({mesh:0})),meshes:[{},{},{},{}]})); const padded=Buffer.alloc(Math.ceil(json.length/4)*4,32); json.copy(padded);
  const glb=Buffer.alloc(20+padded.length); glb.write("glTF"); glb.writeUInt32LE(2,4); glb.writeUInt32LE(glb.length,8); glb.writeUInt32LE(padded.length,12); glb.write("JSON",16); padded.copy(glb,20);
  await writeFile(join(run.root,"assembly","current-assembly.glb"),glb); run.focused.assembly.glbSha256=hash(glb); await run.writeFocused("assembly"); await run.writeMarker();
  await assert.rejects(run.read(), /occurrence evidence/);
});

test("refuses changed Viewer texture or wrong source original", async () => {
  const run = await caseFiles(); await writeFile(join(run.root,"cold","viewer-frame-0.png"),"tampered");
  await assert.rejects(run.read(), /texture or original changed/);
  await writeFile(join(run.root,"cold","viewer-frame-0.png"),"texture-0");
  run.focused.cold.coldViewerCapturePixels[0].originalSha256 = hash("wrong original"); await run.writeFocused("cold"); await run.writeMarker();
  await assert.rejects(run.read(), /texture or original changed/);
});

test("large backup evidence binds source, copy, reopen timing and exact bytes", async () => {
  const run = await caseFiles();
  const large = run.reports.get("large-reopen");
  const reopen = large.steps.find(row => row.id === "shell-large-archive").details;
  const original = reopen.archiveSha256;
  reopen.archiveSha256 = hash("different archive");
  await run.writeReport("large-reopen"); await run.writeMarker();
  await assert.rejects(run.read(), /Large archive reopen evidence/);
  reopen.archiveSha256 = original;
  const portable = reopen.portableSha256; reopen.portableSha256 = hash("different portable bytes");
  await run.writeReport("large-reopen"); await run.writeMarker();
  await assert.rejects(run.read(), /Large archive reopen evidence/);
  reopen.portableSha256 = portable; reopen.reloaded.ms = 60001;
  await run.writeReport("large-reopen"); await run.writeMarker();
  await assert.rejects(run.read(), /Large archive reopen evidence/);
  reopen.reloaded.ms = 3100;
  await run.writeReport("large-reopen"); await run.writeMarker();
  await writeFile(join(run.root, "large-prepare", "large-composite.semio-archive"), "changed");
  await assert.rejects(run.read());
});

test("gallery and image controls require their own completed authenticated evidence", async () => {
  const run = await caseFiles();
  for (const [group, index] of [["walk", 1], ["walk", 2], ["walk", 3], ["pagination", 0], ["pagination", 1], ["pagination", 2], ["pagination", 3], ["editor", 2], ["editor", 3], ["cold", 1]]) {
    const steps = run.focused[group].steps; const removed = steps.splice(index, 1)[0];
    await run.writeFocused(group); await run.writeMarker();
    await assert.rejects(run.read(), /evidence is incomplete/);
    steps.splice(index, 0, removed);
    await run.writeFocused(group); await run.writeMarker();
  }
  run.focused.walk.inputArchiveSha256 = hash("different archive");
  await run.writeFocused("walk"); await run.writeMarker();
  await assert.rejects(run.read(), /did not use the fresh archive/);
});

test("focused archive and plane witnesses reject substitutions", async () => {
  const run = await caseFiles();
  run.focused.editor.photoPlanes = ["cam-1#picture", "cam-1#picture"];
  await run.writeFocused("editor"); await run.writeMarker();
  await assert.rejects(run.read(), /photo-plane evidence/);
  run.focused.editor.photoPlanes = ["cam-1#picture", "cam-2#picture"];
  run.focused.editor.inputArchiveSha256 = hash("different archive");
  await run.writeFocused("editor"); await run.writeMarker();
  await assert.rejects(run.read(), /did not use the fresh archive/);
  run.focused.editor.inputArchiveSha256 = run.focused.fresh.archiveSha256;
  await run.writeFocused("editor");
  run.focused.pagination.inputArchiveSha256 = run.focused.fresh.archiveSha256;
  await run.writeFocused("pagination"); await run.writeMarker();
  await assert.rejects(run.read(), /Pagination must import its own 26 pictures/);
});
