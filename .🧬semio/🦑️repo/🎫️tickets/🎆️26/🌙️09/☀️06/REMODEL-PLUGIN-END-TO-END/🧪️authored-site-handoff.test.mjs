import { afterEach, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { readRemodelBrowserEvidenceV1, remodelBrowserGroupsV1, remodelBrowserRunEnvironmentV1 } from "./📜️verify-remodel-local-site.mjs";
import fixture from "./🧫️authored-site-handoff.json" with { type: "json" };
import archive from "./🧪️remodel-live-journey/🧫️large-archive.json" with { type: "json" };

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
  const reconstructionWitness = { vertices: 3, triangles: 1, textures: 1, geometrySha256: hash("synthetic triangle geometry") };
  const thumbnail = { width: 256, height: 256, bytes: 42, sha256: hash("synthetic 3D preview") };
  const reports = new Map();
  for (const [group, browser, selection] of remodelBrowserGroupsV1(fixture.format)) {
    const steps = selection.split(",").map(id => {
      const reopened = { route: "both", before: {}, reloaded: { cover: true, ms: 3100 }, listed: { cover: true, ms: 3600 } };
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
      copy.details = { fixtureSha256: archive.sha256, canonicalBytes: 8388609, identities: { original: "first", copy: "second" }, nativeRoots: { original: "root-first", copy: "root-second", retained: "root-first", schema: "remodeling.scene" }, before, copied: before, retained: before };
    }
    reports.set(group, { passed: true, browser, url: fixture.origin, steps, core: { candidateReceiptSha256: pin, runtimeManifestSha256: audit.runtimeManifestSha256, sha256: core, browserRoute: { sha256: core, bytes: fixture.bytes, split: true, contentType: "application/octet-stream" } } });
  }
  const writeReport = async group => { marker.browserJourneys[group] = await put(join(root, group, "report.json"), reports.get(group)); };
  const writeMarker = () => put(join(root, "browser-journeys-passed.json"), marker);
  for (const group of reports.keys()) await writeReport(group);
  await writeMarker();
  return { root, pin, core, audit, marker, reports, writeReport, writeMarker, read: () => readRemodelBrowserEvidenceV1(root, pin, core) };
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
