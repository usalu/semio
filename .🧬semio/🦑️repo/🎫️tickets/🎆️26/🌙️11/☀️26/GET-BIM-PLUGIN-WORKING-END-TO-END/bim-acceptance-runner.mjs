import { publishBimProofV1 } from "./bim-proof-publication.mjs";
import { PNG_EVIDENCE_MAX_BYTES_V1, validatePngEvidenceV1 } from "./bim-png-evidence.mjs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { closeSync, existsSync, openSync, readdirSync, writeSync } from "node:fs";
import { lstat, mkdir, readFile, rename, stat, writeFile } from "node:fs/promises";
import { isAbsolute, join, resolve, win32 } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { recordHousePairV1 } from "./bim-house-pair-evidence.mjs";
import { assertGuardedBimComponentReceiptV1, readGuardedBimBuildV1 } from "./bim-compiled-component.ts";
import { componentReceiptValueV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import { cargoRequestedProfileV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🟦️.ts";
import { closedCargoWorkspaceSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

export function argumentsV1(args) {
  const values = { sources: [], sourcePins: new Map(), scenarios: [], worldFormats: false, houseSheetsBcf: false };
  for (let i = 0; i < args.length; i++) {
    const key = args[i];
    if (key === "--pages-full") {
      assert.equal(values.pagesFull, undefined, "Duplicate option --pages-full");
      values.pagesFull = true;
      continue;
    }
    if (key === "--keep-going") {
      assert.equal(values.keepGoing, undefined, "Duplicate option --keep-going");
      values.keepGoing = true;
      continue;
    }
    const value = args[++i];
    assert.ok(value && !value.startsWith("--"), `Missing value for ${key}`);
    if (key === "--source") values.sources.push(value.replaceAll("\\", "/"));
    else if (key === "--source-sha256") {
      const match = /^([a-f0-9]{64})=(.+)$/u.exec(value);
      assert.ok(match, "Provide --source-sha256 as sha256=relative/source/path");
      const [, digest, raw] = match;
      const path = raw.replaceAll("\\", "/");
      assert.ok(!values.sourcePins.has(path), "Duplicate source pin " + path);
      values.sourcePins.set(path, digest);
      values.sources.push(path);
    }
    else if (key === "--scenario") {
      const scenario = [...scenariosV1, ...optionalScenariosV1].find(row => row.name === value);
      assert.ok(scenario, `Unknown scenario ${value}`);
      assert.ok(!values.scenarios.includes(scenario), `Duplicate scenario ${value}`);
      values.scenarios.push(scenario);
    }
    else if (key === "--formats") {
      assert.ok(value === "world" || value === "all", `Unknown formats ${value}`);
      assert.equal(values.worldFormats, false, "Duplicate --formats");
      values.worldFormats = true;
      values.houseSheetsBcf = value === "all";
    }
    else {
      assert.ok(["--source-root", "--source-origin", "--source-cut", "--publication", "--provenance", "--guarded-build", "--guarded-build-sha256", "--component-sha256", "--url", "--site", "--ifc-reader", "--house-isolated", "--gbxml-diagnostics", "--surface-probe", "--candidate-pin"].includes(key), `Unknown option ${key}`);
      assert.equal(values[key], undefined, `Duplicate option ${key}`);
      values[key] = value;
    }
  }
  assert.ok(isAbsolute(values["--source-root"] || ""), "An absolute pinned source root is required");
  assert.ok(isAbsolute(values["--provenance"] || ""), "An absolute run provenance path is required");
  assert.match(values["--component-sha256"] || "", /^[a-f0-9]{64}$/u);
  if (values["--source-cut"] !== undefined) assert.match(values["--source-cut"], /^[a-f0-9]{64}$/u);
  if (values["--publication"] !== undefined) {
    assert.ok(["source-cut", "release"].includes(values["--publication"]), "Unknown publication scope");
    if (values["--publication"] === "source-cut") assert.ok(values["--source-cut"], "A cut-scoped publication requires an exact source cut");
  }
  if (values["--site"] !== undefined) {
    assert.ok(isAbsolute(values["--site"]) && values["--publication"] === "release" && values["--url"] === undefined, "An absolute static site requires release publication and no URL");
  }
  if (values["--candidate-pin"] !== undefined) assert.ok(values["--site"] && values["--publication"] === "release" && /^[a-f0-9]{64}$/u.test(values["--candidate-pin"]), "Candidate pin requires a local release site and a lowercase SHA-256");
  if (values["--source-origin"] !== undefined) assert.ok(isAbsolute(values["--source-origin"]) && values["--source-cut"] && values["--candidate-pin"], "An absolute managed source origin requires a pinned candidate and source cut");
  if (values["--guarded-build"] !== undefined || values["--guarded-build-sha256"] !== undefined) {
    assert.ok(values["--source-origin"] && isAbsolute(values["--guarded-build"] ?? "") && /^[a-f0-9]{64}$/u.test(values["--guarded-build-sha256"] ?? ""),
      "Split compiler provenance requires an absolute guarded build receipt and SHA-256 with the managed source origin");
  }
  if (values.scenarios.some(row => row.pinned)) assert.ok(values["--candidate-pin"], "This scenario requires a pinned release candidate");
  if (values["--ifc-reader"] !== undefined) assert.equal(values["--ifc-reader"], "installed", "Unknown IFC reader");
  if (values["--surface-probe"] !== undefined) assert.equal(values["--surface-probe"], "on", "Unknown surface probe mode");
  values.sources = [...new Set(values.sources)];
  assert.ok(values.sources.length > 0 && values.sources.every(path => !isAbsolute(path) && !win32.isAbsolute(path) && path.split("/").every(part => part && part !== "." && part !== "..")), "Provide relative source paths");
  if (values.pagesFull) {
    assert.ok(values["--candidate-pin"] && values["--source-cut"], "Full acceptance requires a pinned Pages candidate and source cut");
    assert.ok(values.scenarios.length === 0 && !values.worldFormats && !values["--house-isolated"], "Full Pages acceptance is a standalone scope");
  }
  if (values.scenarios.length === 0) values.scenarios.push(...scenariosV1.filter(row => !row.pinned || values["--candidate-pin"]));
  if (values.pagesFull) values.scenarios.push(...optionalScenariosV1);
  assert.ok(!values.worldFormats || values.scenarios.some(row => row.name === "house"), "World formats require the House scenario");
  const isolated = values.pagesFull ? "all" : values["--house-isolated"];
  if (isolated !== undefined) {
    assert.ok(!values.worldFormats && values.scenarios.some(row => row.name === "house"), "Isolated House mode requires House and excludes combined formats");
    const formats = isolated === "all" ? houseExportPhasesV1.map(row => row.format) : isolated.split(",");
    assert.equal(new Set(formats).size, formats.length, "Duplicate isolated House format");
    const phases = formats.map(format => {
      const phase = houseExportPhasesV1.find(row => row.format === format);
      assert.ok(phase, `Unknown isolated House format ${format}`);
      return phase;
    });
    values.scenarios = values.scenarios.flatMap(row => row.name === "house" ? phases : [row]);
  }
  if (values["--gbxml-diagnostics"] !== undefined) {
    assert.equal(values["--gbxml-diagnostics"], "observe", "Unknown gbXML diagnostics mode");
    assert.ok(isolated !== undefined && values.scenarios.some(row => row.name === "house-gbxml"), "gbXML diagnostics require an isolated House gbXML phase");
  }
  if (values["--candidate-pin"] && values["--source-cut"] && hasFullPagesBrowserCoverage(values.scenarios.map(row => row.name))) {
    assert.ok(values["--source-origin"] && values["--guarded-build"] && values["--guarded-build-sha256"], "Full Pages acceptance requires managed source origin and guarded build receipt and SHA-256");
  }
  const url = new URL(values["--url"] ?? "http://127.0.0.1:6307");
  assert.ok(["http:", "https:"].includes(url.protocol) && url.pathname === "/" && !(url.search || url.hash || url.username || url.password), "Provide an HTTP(S) playground origin");
  values.home = url.origin;
  return values;
}

export async function publicationModuleV1(workspace, options) {
  const api = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts");
  const { browserProductRootsV1 } = await import(pathToFileURL(api).href);
  const scope = options["--publication"] === "source-cut" ? { version: 1, sourceDigest: options["--source-cut"] } : undefined;
  return join(browserProductRootsV1(workspace, options["--publication"] === "release" ? "release" : "prototype", scope).modules, "🏬️bim");
}

export function validateManifestV1(manifest) {
  const apps = manifest?.manifest?.apps?.filter(app => app.id === "s.bim.model@1/*#viewer");
  assert.equal(apps?.length, 1, "Expected one Viewer app");
  const commands = apps[0].commands?.filter(command => command.id === "setActiveExample");
  assert.equal(commands?.length, 1, "Expected one Viewer setActiveExample command");
  const command = commands[0];
  assert.equal(command.kind, "view");
  assert.equal(command.semantics?.execution?.interactiveJob, "migrated");
  assert.equal(command.args?.length, 1);
  assert.equal(command.args[0].id, "exampleId");
  assert.equal(command.args[0].required, true);
  assert.equal(command.args[0].schema?.kind, "string");
}

/** 🔏 Binds the compiler receipt and its source directory to the exact guarded BIM build. */
export function guardedCompilerRootV1(build, expected) {
  const compiler = build?.compiler;
  assert.ok(build?.schema === "semio.bim.quarantined-build/v1" && isAbsolute(build.laneRoot ?? "")
    && build.candidateDigest === expected.sourceCut && compiler && isAbsolute(compiler.sourceRoot ?? "")
    && compiler.provenance === expected.provenance && compiler.provenanceSha256 === expected.digest
    && compiler.componentSha256 === expected.component, "The guarded BIM build and compiler provenance differ");
  return compiler.sourceRoot;
}

async function guardedCompilerSourceV1(options, provenanceDigest, signal) {
  const buildPath = options["--guarded-build"];
  if (!buildPath) return { root: options["--source-root"] };
  const build = await readGuardedBimBuildV1(buildPath, options["--guarded-build-sha256"], signal);
  const root = guardedCompilerRootV1(build, {
    sourceCut: options["--source-cut"], provenance: options["--provenance"],
    digest: provenanceDigest, component: options["--component-sha256"],
  });
  return { root, compiler: build.compiler };
}

export function provenanceInputsV1(native, sourceRoot, paths) {
  assert.equal(native.schema, "semio.cargo.provenance-receipt/v1");
  assert.equal(native.cwd, sourceRoot);
  assert.equal(native.status, 0);
  const hashes = new Map(paths.map(path => [path, new Set()]));
  for (const unit of native.units) {
    if (!unit.message.filenames?.some(file => file.replaceAll("\\", "/").includes("/wasm32-wasip2/"))) continue;
    for (const index of unit.inputs) {
      const [path, kind, sha] = native.inputs[index];
      if ((native.strings[kind] ?? kind) !== "file") continue;
      const observed = native.strings[path] ?? path;
      const absolute = observed.replaceAll("\\", "/");
      const root = sourceRoot.replaceAll("\\", "/");
      const suffix = absolute.split(/\/s\/bim-[^/]+\//u)[1] ?? (absolute.startsWith(root + "/") ? absolute.slice(root.length + 1) : "");
      const authored = suffix.startsWith(".cache/w/") ? closedCargoWorkspaceSourceV1(observed, sourceRoot) : suffix;
      hashes.get(authored)?.add(sha);
    }
  }
  for (const [path, candidates] of hashes) assert.equal(candidates.size, 1, `No unique WASM compiler input for ${path}`);
  return hashes;
}

/** 🏭 Requires the production BIM identity and the exact governed component bytes. */
export function verifyBimReleaseReceiptV1(receipt, expectedSha256) {
  const component = componentReceiptValueV1(receipt);
  assert.equal(component.profile, "release", "Expected a release component");
  assert.ok(component.pluginId === "bim" && component.packageId === "semio:bim", "Expected the BIM component identity");
  assert.equal(component.wasmSha256, expectedSha256, "The release component differs from the requested build");
  return component;
}

/** 🛠️ Requires the native producer's actual locked Cargo release invocation. */
export function verifyBimReleaseInvocationV1(native) {
  assert.ok(native?.schema === "semio.cargo.provenance-receipt/v1"
    && native.status === 0 && native.cancelled === false
    && typeof native.command === "string" && native.command
    && typeof native.manifest === "string" && native.manifest
    && Array.isArray(native.args) && native.args.every(value => typeof value === "string"),
  "Expected a successful native Cargo build receipt");
  const starts = [];
  for (const [position, arg] of native.args.entries()) {
    if (arg === "build" && native.args[position + 1] === "--locked"
      && native.args[position + 2] === "--manifest-path" && native.args[position + 3] === native.manifest) starts.push(position);
  }
  assert.equal(starts.length, 1, "Expected one locked Cargo build invocation");
  assert.equal(cargoRequestedProfileV1(native.args.slice(starts[0] + 4)), "release", "Expected the native Cargo release profile");
}

export function verifyBimCompilerArtifactV1(native, expectedSha256) {
  const component = "semio_hub_bim_component";
  const normalize = path => path.replaceAll("\\", "/");
  let matches = 0;
  for (const { message, artifacts } of native.units) {
    if (message.reason !== "compiler-artifact" || message.target?.name !== component) continue;
    const outputs = new Set((message.filenames ?? []).map(normalize).filter(file => file.includes("/wasm32-wasip2/") && file.endsWith("/" + component + ".wasm")));
    for (const artifact of artifacts ?? []) {
      const file = native.strings[artifact.path] ?? artifact.path;
      if (typeof file !== "string" || !outputs.has(normalize(file))) continue;
      if (artifact.sha256 === expectedSha256 && (artifact.stagedSha256 === undefined || artifact.stagedSha256 === expectedSha256)) matches++;
    }
  }
  assert.equal(matches, 1, "No unique compiled BIM component matches the requested raw SHA-256");
}

export async function verifySourceDigestsV1(sourceRoot, inputs, sourcePins) {
  const actual = new Map();
  for (const [path, hashes] of inputs) {
    const digest = createHash("sha256").update(await readFile(resolve(sourceRoot, path))).digest("hex");
    assert.ok(hashes.has(digest), "Compiler provenance differs from pinned source: " + path);
    actual.set(path, digest);
  }
  for (const [path, expected] of sourcePins) assert.equal(actual.get(path), expected, "Captured source differs from required fix: " + path);
  return actual;
}

export const scenariosV1 = [
  { name: "house-viewer", example: "house", viewer: true },
  { name: "house", example: "house", file: "Family-House.ifc", oracle: "house" },
  { name: "office", example: "office", file: "Office-Building.ifc", oracle: "office" },
  { name: "demo-edited", example: "demo", edit: true, file: "Demo-Audit-42.ifc", oracle: "demoEdited", memory: 2048 },
  { name: "model-from-scratch", example: "house", script: "bim-model-from-scratch.ts", file: "Model-From-Scratch.ifc", ifcOracle: "bim-model-from-scratch-ifc.py" },
  { name: "small-house", example: "house", script: "bim-small-house.ts", file: "Small-House.ifc", ifcOracle: "bim-small-house-ifc.py" },
  { name: "documents", example: "house", script: "bim-documents.ts" },
  { name: "narrow-accessibility", example: "house", script: "bim-narrow-accessibility.ts", pinned: true, optIn: true },
  ...["gaps-editing", "gaps-views", "gaps-groups", "gaps-annotations", "gaps-files", "gaps-offline", "gaps-large-ifc"].map(name => ({ name, group: name, example: "house", script: "bim-acceptance-gaps.ts", ...(name === "gaps-offline" ? { pinned: true, optIn: true } : {}), ...(name === "gaps-files" ? { file: "Groups-And-Notes.ifc", ifcOracle: "bim-gaps-ifc.py" } : {}) })),
];

export const optionalScenariosV1 = [
  { name: "wall-semantic-preview", example: "house", group: "gaps-editing", checks: "wall-semantic-preview", script: "bim-acceptance-gaps.ts" },
  { name: "library-two-tab", example: "house", script: "bim-library-two-tab.ts", pinned: true },
];

export const houseExportPhasesV1 = [["ifc", "Family-House.ifc"], ["glb", "Family-House.glb"], ["gbxml", "Family-House.gbxml"], ["svg", "Family-House.svg"], ["bcf", "Family-House.bcfzip"], ["pdf", "Family-House-sheets.pdf"]].map(([format, file]) => ({ name: "house-" + format, example: "house", format, file, oracle: "house" }));

/** 🧾 The full release's gap scenarios and their explicit check subsets. */
export const pagesGapScenariosV1 = [...scenariosV1, ...optionalScenariosV1].filter(row => row.group);

const pagesBrowserScenarios = new Set([...scenariosV1.filter(row => row.name !== "house"), ...houseExportPhasesV1, ...optionalScenariosV1].map(row => row.name));
const hasFullPagesBrowserCoverage = scenarios => Array.isArray(scenarios) && scenarios.length === pagesBrowserScenarios.size
  && new Set(scenarios).size === scenarios.length && scenarios.every(name => pagesBrowserScenarios.has(name));

/** 🧾 Binds a complete automated browser run to one candidate, source cut and pending visual inventory. */
export function pagesBrowserProofV1({ candidateSha256, componentSha256, sourceCut, provenanceSha256, releaseSha256, visualManifestSha256, suiteSha256, scenarios }) {
  const identities = { candidateSha256, componentSha256, sourceCut, provenanceSha256, releaseSha256, visualManifestSha256, suiteSha256 };
  assert.ok(Object.values(identities).every(value => typeof value === "string" && /^[0-9a-f]{64}$/u.test(value)), "Invalid Pages browser evidence digest");
  assert.ok(hasFullPagesBrowserCoverage(scenarios), "Pages evidence requires full browser scenario coverage");
  return { schema: "semio.bim.pages-browser-proof/v1", ...identities, scenarios };
}


/** 🔒 Verifies the pinned canonical browser proof and its exact expected candidate identity. */
export function verifyPagesBrowserProofV1(bytes, pin, expected) {
  assert.ok(typeof pin === "string" && /^[0-9a-f]{64}$/u.test(pin) && createHash("sha256").update(bytes).digest("hex") === pin, "Pages browser proof digest differs");
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  const proof = pagesBrowserProofV1(JSON.parse(text));
  assert.equal(text, JSON.stringify(proof, null, 2) + "\n", "Unexpected Pages browser proof schema");
  for (const field of ["candidateSha256", "componentSha256", "releaseSha256", "sourceCut", "provenanceSha256"]) assert.equal(proof[field], expected[field], `Pages browser proof identity differs: ${field}`);
  return proof;
}

export function scenarioEnvironmentV1(env, sha, scenario, worldFormats = false, houseSheetsBcf = false, gbxmlDiagnostics = undefined) {
  const houseWorld = worldFormats && scenario.name === "house";
  const hasGbxml = scenario.format === "gbxml" || houseWorld;
  const observe = gbxmlDiagnostics === "observe" && scenario.name === "house-gbxml" && scenario.format === "gbxml" && !worldFormats;
  const clean = Object.fromEntries(Object.entries(env).filter(([key]) => !["BIM_SMOKE_GUEST_DIAGNOSTICS", "BIM_SMOKE_GUEST_CONSOLE", "BIM_SMOKE_GBXML_GUARD", "BIM_SMOKE_GBXML_PROCESS"].includes(key)));
  return { ...clean, BIM_SMOKE_HOUSE_FORMAT: scenario.format ?? "", BIM_SMOKE_COMPONENT_SHA256: sha, BIM_SMOKE_EXAMPLE: scenario.example, BIM_SMOKE_VIEWER_ONLY: scenario.viewer ? "1" : "0", BIM_SMOKE_EDIT_DEMO: scenario.edit ? "1" : "0", BIM_SMOKE_ARCHIVE: scenario.edit ? "1" : "0", BIM_SMOKE_VERIFY_CAMERA: scenario.edit ? "1" : "0", BIM_SMOKE_TRACE: "1", ...(hasGbxml ? { BIM_SMOKE_GUEST_DIAGNOSTICS: observe ? "1" : "0", BIM_SMOKE_GBXML_GUARD: "1" } : {}), ...(observe ? { BIM_SMOKE_GUEST_CONSOLE: "observe", BIM_SMOKE_GBXML_PROCESS: "1" } : {}), BIM_SMOKE_ACTOR_RING: "0", BIM_SMOKE_REPLAY: "0", BIM_SMOKE_WORLD_FORMATS: houseWorld ? "1" : "0", BIM_SMOKE_HOUSE_SHEETS_BCF: houseSheetsBcf && scenario.name === "house" ? "1" : "0", ...(scenario.group ? { BIM_SMOKE_GROUP: scenario.group } : {}), BIM_SMOKE_CHECKS: scenario.checks ?? "" };
}

export async function scenarioOutputV1(folder, scenario) {
  assert.match(scenario.name, /^[a-z][a-z0-9-]*$/u);
  const output = join(folder, scenario.name);
  await mkdir(output);
  return output;
}

export async function runScenariosV1(runScenario, scenarios = scenariosV1, { keepGoing, signal, afterScenario } = {}) {
  const failures = [];
  for (const scenario of scenarios) {
    signal?.throwIfAborted();
    try {
      await runScenario(scenario);
    } catch (error) {
      signal?.throwIfAborted();
      if (!keepGoing) throw error;
      failures.push({ scenario: scenario.name, error });
    }
    signal?.throwIfAborted();
    await afterScenario?.();
  }
  return failures;
}


/** 🧾 Resolves the exact checks and locales a gap scenario must execute. */
export async function expectedGapChecksV1(group, checks, profile = "standard") {
  const { parseGapOptions, languageRuns } = await import("./bim-acceptance-gaps.ts");
  const options = parseGapOptions([], { BIM_SMOKE_URL: "http://127.0.0.1", BIM_SMOKE_OUTPUT_DIR: ".", BIM_SMOKE_GROUP: group, BIM_SMOKE_CHECKS: checks ?? "" });
  const expected = languageRuns(options.checks).flatMap(([language, rows]) => rows.map(row => ({
    check: language === "de" ? row.id + "-de" : row.id,
    look: row.look ?? null,
  })));
  if (profile === "schedule-outline" && group === "gaps-views" && !checks &&
      !expected.some(row => row.check === "sheet-first-schedule-place")) {
    const look = "the first Schedule outline follows the pointer and agrees with the printed table frame";
    expected.push({ check: "sheet-first-schedule-place", look }, { check: "sheet-first-schedule-place-de", look });
  }
  assert.ok(expected.length > 0 && new Set(expected.map(row => row.check)).size === expected.length, "Invalid expected gap coverage");
  return expected;
}

/** 🧾 Rejects incomplete, repeated, foreign or failed gap results. */
export function validateGapReportV1(report, group, origin, expected) {
  assert.equal(report?.url, origin, "Gap report origin changed");
  assert.ok(Array.isArray(report.checks) && report.checks.length > 0, "Empty gap report");
  assert.ok(Array.isArray(expected) && expected.length > 0, "Missing expected gap coverage");
  const requirements = new Map(expected.map(row => [row.check, row.look]));
  const actual = new Set(report.checks.map(row => row?.check));
  assert.ok(requirements.size === expected.length && report.checks.length === expected.length
    && actual.size === expected.length && [...actual].every(check => requirements.has(check)), "Gap report coverage differs from the requested checks and locales");
  for (const row of report.checks) {
    assert.ok(row?.group === group && typeof row.check === "string" && /^[a-z0-9-]+$/u.test(row.check)
      && ["ok", "look"].includes(row.status), "Gap report check is unsuccessful or invalid");
    const look = requirements.get(row.check);
    if (look === null) assert.ok(row.status === "ok" && row.look === null, "Gap report changed the automated check " + row.check);
    else assert.ok(typeof look === "string" && look.length > 0 && row.status === "look" && row.look === look,
      "Gap report omitted or changed required visual review for " + row.check);
  }
}

/** 🖼️ Collects exact screenshots and the report digest for a completed browser scenario. */
export async function readGapReportV1(output, group, origin, signal, expected) {
  const reportPath = join(output, "acceptance-gaps.json");
  const info = await lstat(reportPath);
  assert.ok(info.isFile() && info.size <= 4 * 1024 * 1024, "Invalid gap report");
  const bytes = await readFile(reportPath, { signal });
  const report = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  validateGapReportV1(report, group, origin, expected);
  const review = [], screenshots = new Set();
  for (const row of report.checks) {
    signal?.throwIfAborted();
    if (row.status === "ok") continue;
    const { check, look, screenshot: name } = row;
    assert.ok(typeof look === "string" && look.trim() && typeof name === "string"
      && /^\d+-[a-z0-9-]+\.png$/u.test(name) && !screenshots.has(name), "Missing visual evidence for " + check);
    screenshots.add(name);
    const screenshot = join(output, name);
    const before = await lstat(screenshot).catch(error => {
      if (error.code === "ENOENT") throw new Error("Missing visual evidence for " + check);
      throw error;
    });
    assert.ok(before.isFile() && before.size <= PNG_EVIDENCE_MAX_BYTES_V1, "Missing visual evidence for " + check);
    const bytes = await readFile(screenshot, { signal });
    const after = await lstat(screenshot);
    await validatePngEvidenceV1(bytes, signal);
    assert.ok(before.dev === after.dev && before.ino === after.ino && before.size === bytes.length
      && after.size === bytes.length && before.ctimeMs === after.ctimeMs && before.mtimeMs === after.mtimeMs,
    "Visual evidence changed for " + check);
    review.push({ check, group, look, screenshot: name, sha256: createHash("sha256").update(bytes).digest("hex") });
  }
  return { review, sha256: createHash("sha256").update(bytes).digest("hex") };
}

/** 🖼️ Returns the visual rows after validating the complete gap report. */
export async function collectVisualReviewV1(output, group, origin, signal, expected) {
  return (await readGapReportV1(output, group, origin, signal, expected)).review;
}

export function acceptanceEvidenceV1(folder, scenarios, pendingVisual = 0) {
  const verdict = pendingVisual === 0 ? "Acceptance passed"
    : `Automated acceptance passed; ${pendingVisual} visual ${pendingVisual === 1 ? "check" : "checks"} pending`;
  return `${verdict}; scenarios: ${scenarios.map(scenario => scenario.name).join(", ")}; evidence: ${folder}`;
}

export function ifcOracleArgsV1(reader, oracle, ...inputs) {
  if (reader === "installed") return ["tools", "exec", "--light", "python", "--", "-c", "import importlib.metadata, ifcopenshell, runpy, sys; version = importlib.metadata.version('ifcopenshell'); actual = ifcopenshell.version; version == actual == '0.8.4.post1' or sys.exit(f'Expected IfcOpenShell 0.8.4.post1, got distribution {version}, module {actual}'); sys.argv = sys.argv[1:]; runpy.run_path(sys.argv[0], run_name='__main__')", oracle, ...inputs];
  return ["tools", "exec", "uv", "--", "run", "--offline", "--no-project", "--python", "3.12", "--with", "ifcopenshell==0.8.4.post1", "python", oracle, ...inputs];
}

const ticket = fileURLToPath(new URL(".", import.meta.url));
const generated = join(ticket, "🗑️generated");

const pythonEnvironments = fileURLToPath(new URL("../../../../../../../.cache/b/d/m/python/environments/", import.meta.url));

/** 🐍️ The managed environment's Python, which carries the independent readers; undefined where it was never set up. */
export function managedPythonV1(directory = pythonEnvironments) {
  if (!existsSync(directory)) return undefined;
  return readdirSync(directory).map(name => join(directory, name, "bin", "python")).find(python => existsSync(python));
}

export function acceptanceRuntimeV1(args, env) {
  const capacity = args[0] === "capacity" && args[1] === "run" ? args.indexOf("--") : -1;
  const toolArgs = capacity >= 0 ? args.slice(capacity + 1) : ["repo", ...args];
  const [command, tools, exec, light, tool, boundary, ...payload] = toolArgs;
  const runtime = tool === "bun" ? env.SEMIO_TOOL_BUN : tool === "python" ? env.SEMIO_TOOL_PYTHON : undefined;
  if (command !== "repo" || tools !== "tools" || exec !== "exec" || light !== "--light" || boundary !== "--" || !runtime || !isAbsolute(runtime)) return { args, env };
  const hostEnv = { ...env };
  delete hostEnv.SEMIO_MACHINE_STATE_DIRECTORY;
  const grant = capacity >= 0 ? args.slice(0, capacity) : ["capacity", "run", "--memory=1024", "--cpu=1", "--jobs=1"];
  return { args: [...grant, "--", runtime, ...payload], env: hostEnv };
}

export async function run(command, args, env, log, signal) {
  signal?.throwIfAborted();
  if (command === "repo") ({ args, env } = acceptanceRuntimeV1(args, { ...env, SEMIO_TOOL_PYTHON: managedPythonV1() ?? env.SEMIO_TOOL_PYTHON }));
  signal?.throwIfAborted();
  console.log(`Starting ${log}`);
  const fd = openSync(log, "wx");
  try {
    await runOwnedCommand(command, args, process.cwd(), log, 0, {
      env, signal, input: "", outputStyle: "stream-without-prefixes",
      output: { maximumBytes: 65536, maximumLines: 65536, stream: true },
      outputConsumer: bytes => {
        let offset = 0;
        while (offset < bytes.length) {
          const written = writeSync(fd, bytes, offset, bytes.length - offset);
          if (!written) throw new Error("Cannot write acceptance log " + log);
          offset += written;
        }
      },
    });
    signal?.throwIfAborted();
  } finally {
    closeSync(fd);
  }
}

async function json(url, signal) {
  const timeout = AbortSignal.timeout(10000);
  const response = await fetch(url, { signal: AbortSignal.any([signal, timeout]), cache: "no-store" });
  assert.equal(response.status, 200, String(url));
  return response.json();
}

export async function withAcceptanceSourceCutV1(workspace, sourceRoot, digest, signal, hold, body) {
  return hold(workspace, sourceRoot, signal, async snapshot => {
    assert.equal(snapshot.origin, resolve(workspace), "Managed checkout origin mismatch");
    assert.equal(snapshot.root, resolve(sourceRoot), "Managed checkout root mismatch");
    assert.equal(snapshot.digest, digest, "Managed checkout source cut mismatch");
    signal.throwIfAborted();
    const result = await body();
    signal.throwIfAborted();
    return result;
  });
}

/** 🌐 Opens the independently pinned candidate or the existing physical site host. */
export async function openAcceptanceSiteV1(options, signal, ports = {}) {
  if (options["--candidate-pin"]) {
    const compact = ports.compact ?? (await import("./site/compact-host.mjs")).serveCompactCandidateV1;
    return compact(options["--site"], options["--candidate-pin"], signal);
  }
  const host = ports.physical ?? await import(pathToFileURL(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
  const site = await host.serveStaticSite(options["--site"]);
  return { ...site, close: () => host.closeStaticSite(site.server) };
}

/** 🧾 Binds browser verification to the held source and separate compiler publication. */
export function acceptanceBrowserEnvironmentV1(environment, options, publicationModule) {
  const clean = Object.fromEntries(Object.entries(environment).filter(([key]) => !key.startsWith("BIM_")));
  return { ...clean, BIM_SMOKE_URL: options.home, BIM_SOURCE_ROOT: options.runtimeRoot ?? options["--source-root"], BIM_NATIVE_PROVENANCE: options["--provenance"], BIM_PUBLICATION_MODULE: publicationModule, BIM_VERIFY_CORES: "1", BIM_STATIC_CORES: options["--publication"] === "release" ? "1" : "0", BIM_REQUIRE_CURRENT: "1", ...(options["--site"] ? { BIM_LOCAL_SITE: "1" } : {}), ...(options["--candidate-pin"] ? { BIM_COMPACT_SITE: "1" } : {}), ...(options["--ifc-reader"] === "installed" ? { BIM_IFC_READER: "installed" } : {}), ...(options["--publication"] === "release" ? { BIM_RELEASE_COMPONENT_SHA256: options["--component-sha256"] } : {}), PYTHONDONTWRITEBYTECODE: "1" };
}

export async function main(args) {
  const options = argumentsV1(args);
  let withdraw;
  const controller = new AbortController();
  const interrupt = () => controller.abort(new Error("Acceptance interrupted"));
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  try {
    const accept = async runtime => {
      const signal = controller.signal;
      const full = options["--candidate-pin"] && options["--source-cut"] && hasFullPagesBrowserCoverage(options.scenarios.map(row => row.name));
      if (!full) return runAcceptanceSessionV1(options, signal);
      if (!runtime) {
        const { withBimBrowserRuntimeV1 } = await import("./bim-browser-runtime.ts");
        return withBimBrowserRuntimeV1({sourceRoot:options["--source-root"],sourceCut:options["--source-cut"],buildPath:options["--guarded-build"],buildPin:options["--guarded-build-sha256"],signal},accept);
      }
      const { captureBrowserSuiteV1 } = await import("./bim-browser-suite.mjs");
      const suite = await captureBrowserSuiteV1({ folder: generated, sourceRoot: options["--source-root"], runtime, signal,
        profile: process.env.BIM_BROWSER_SUITE_PROFILE });
      try {
        await suite.verify();
        const runner = await import(pathToFileURL(join(suite.root, "bim-acceptance-runner.mjs")).href);
        return await runner.runAcceptanceSessionV1({...runner.argumentsV1(args),runtimeRoot:suite.runtimeRoot}, signal, { suite, outputRoot: generated, onPublish: value => { withdraw = value; } });
      } finally {
        await suite.close();
      }
    };
    let result;
    if (options["--source-cut"]) {
      const workspace = process.cwd(), origin = options["--source-origin"] ?? workspace;
      const module = await import(pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
      const hold = options["--source-origin"] === undefined ? module.withExistingCheckoutSnapshotV1
        : (workspace, _sourceRoot, signal, body) => module.withVerifiedCheckoutSnapshotV1({
          workspace, digest: options["--source-cut"], signal, immutableFiles: true,
        }, body);
      result = await withAcceptanceSourceCutV1(origin, options["--source-root"], options["--source-cut"], controller.signal, hold, accept);
    } else result = await accept();
    controller.signal.throwIfAborted();
    console.log(acceptanceEvidenceV1(result.folder, options.scenarios, result.visualCount));
  } catch (error) {
    if (withdraw) await withdraw();
    throw error;
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", interrupt);
  }
}

/** 🌐 Runs one complete acceptance session with the selected static origin and evidence directory. */
export async function runAcceptanceSessionV1(options, signal, execution) {
  let site;
  try {
    if (options["--site"]) {
      assert.ok((await stat(options["--site"])).isDirectory(), "Static site directory required");
      site = await openAcceptanceSiteV1(options, signal);
      options.home = site.origin;
    }
    return await runAcceptanceV1(options, signal, execution);
  } finally {
    if (site) await site.close();
  }
}

async function runAcceptanceV1(options, signal, { suite, outputRoot = generated, onPublish } = {}) {
  const { home } = options;
  const { siteReleaseV1 } = await import("./bim-site-route.mjs");
  const release = options["--site"] ? await siteReleaseV1(home, signal) : null;
  if (options["--candidate-pin"]) assert.notEqual(release?.text, null, "Pinned candidate must declare its release route");
  const moduleUrl = new URL(release?.route ?? "/🔌️plugin-modules/🏬️bim/", home);
  const sourceRoot = options["--source-root"], provenance = options["--provenance"];
  assert.ok((await stat(sourceRoot)).isDirectory());
  assert.ok((await lstat(provenance)).isFile(), "Expected a physical native provenance receipt");
  const provenanceBytes = await readFile(provenance, { signal });
  const provenanceDigest = createHash("sha256").update(provenanceBytes).digest("hex");
  const compiler = JSON.parse(provenanceBytes.toString("utf8"));
  const { root: compilerRoot, compiler: guardedCompiler } = await guardedCompilerSourceV1(options, provenanceDigest, signal);
  const sha = options["--component-sha256"];
  if (options["--publication"] === "release") verifyBimReleaseInvocationV1(compiler);
  const inputs = provenanceInputsV1(compiler, compilerRoot, options.sources);
  verifyBimCompilerArtifactV1(compiler, sha);
  const sourceDigests = await verifySourceDigestsV1(sourceRoot, inputs, options.sourcePins);
  const folder = join(outputRoot, `acceptance-${Date.now()}-${Math.random().toString(16).slice(2, 10)}`);
  await mkdir(outputRoot, { recursive: true });
  await mkdir(folder, { recursive: false });
  if (suite) {
    const bytes = Buffer.from(JSON.stringify(suite.manifest, null, 2) + "\n");
    assert.equal(createHash("sha256").update(bytes).digest("hex"), suite.digest, "Captured browser acceptance suite digest differs");
    await writeFile(join(folder, "pages-browser-suite.json"), bytes, { flag: "wx" });
  }
  const publicationModule = options["--candidate-pin"]
    ? await (await import("./bim-candidate-publication.mjs")).projectCandidatePublicationV1(
      options["--site"], options["--candidate-pin"], release, join(folder, "publication"), signal)
    : await publicationModuleV1(process.cwd(), options);
  if (guardedCompiler) {
    const modelReceipt = await readFile(join(publicationModule,"🧾️receipt.json"),{encoding:"utf8",signal});
    assertGuardedBimComponentReceiptV1(modelReceipt,guardedCompiler);
  }
  const env = { ...acceptanceBrowserEnvironmentV1(process.env, options, publicationModule),
    BIM_COMPILER_SOURCE_ROOT: compilerRoot, BIM_NATIVE_PROVENANCE_SHA256: provenanceDigest,
    ...(release?.text ? { BIM_MODULE_ROUTE: release.route } : {}) };
  const verify = name => run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "verify-bim-publication.ts"), ...options.sources], {...env,BIM_SOURCE_ROOT:sourceRoot}, join(folder, name + ".log"), signal);
  signal.throwIfAborted();
  await verify("publication-before");
  signal.throwIfAborted();
  const receipt = await json(new URL("🧾️receipt.json", moduleUrl), signal);
  if (options["--publication"] === "release") verifyBimReleaseReceiptV1(receipt, sha);
  else assert.equal(receipt.wasmSha256, sha, "Served component does not match the requested run");
  const manifest = await json(new URL("🔣️.json", moduleUrl), signal);
  const localManifest = JSON.parse(await readFile(join(publicationModule, "🔣️.json"), "utf8"));
  assert.deepEqual(manifest, localManifest, "Served manifest differs from publication");
  validateManifestV1(manifest);
  if (options["--candidate-pin"]) await writeFile(join(folder, "candidate.json"), JSON.stringify({ receiptSha256: options["--candidate-pin"], release: release.text, moduleUrl: moduleUrl.href }, null, 2) + "\n");
  await writeFile(join(folder, "receipt.json"), JSON.stringify(receipt, null, 2) + "\n");
  await writeFile(join(folder, "source-inputs.json"), JSON.stringify(Object.fromEntries(sourceDigests), null, 2) + "\n");
  await writeFile(join(folder, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
  const recheckPublication = async () => {
    await suite?.verify();
    if (release?.text !== null && release !== null) assert.equal((await siteReleaseV1(home, signal)).text, release.text, "Site release changed during acceptance");
    assert.deepEqual(await json(new URL("🧾️receipt.json", moduleUrl), signal), receipt, "Publication changed during acceptance");
    assert.deepEqual(await json(new URL("🔣️.json", moduleUrl), signal), manifest, "Manifest changed during acceptance");
  };
  const pairedExports = new Set(), visualReview = [], gapReports = [];
  const houseIfc = "Family-House.ifc", houseBcf = "Family-House.bcfzip";
  const failures = await runScenariosV1(async scenario => {
    const extra = options.worldFormats && scenario.name === "house" ? ["Family-House.glb", "Family-House.gbxml", "Family-House.svg"] : [];
    const sheetsBcf = options.houseSheetsBcf && scenario.name === "house" ? ["Family-House.bcfzip", "Family-House-sheets.pdf"] : [];
    const output = await scenarioOutputV1(folder, scenario);
    const original = scenario.file && join(output, scenario.file);
    const smokeEnv = scenarioEnvironmentV1({ ...env, BIM_SMOKE_OUTPUT_DIR: output }, sha, scenario, options.worldFormats, options.houseSheetsBcf, options["--gbxml-diagnostics"]);
    if (options["--surface-probe"] === "on") smokeEnv.BIM_SMOKE_SURFACE_PROBE = "1";
    await run("repo", ["capacity", "run", `--memory=${scenario.memory ?? 3072}`, "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(ticket, scenario.script ?? "bim-browser-smoke.ts")], smokeEnv, join(folder, scenario.name + ".log"), signal);
    if (scenario.group) {
      const gap = await readGapReportV1(output, scenario.group, home, signal, await expectedGapChecksV1(scenario.group, scenario.checks));
      visualReview.push(...gap.review.map(row => ({ ...row, screenshot: scenario.name + "/" + row.screenshot })));
      gapReports.push({ scenario: scenario.name, sha256: gap.sha256 });
    }
    if (original) {
      assert.ok((await stat(original)).isFile(), `Fresh download missing: ${original}`);
      const download = join(folder, scenario.file);
      await rename(original, download);
      if (!scenario.format || scenario.format === "ifc") await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, scenario.ifcOracle ?? "bim-ifc-oracle.py"), download, ...(scenario.oracle ? [scenario.oracle] : [])), env, join(folder, scenario.name + "-ifc.log"), signal);
      else if (scenario.format === "glb") await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), download], env, join(folder, scenario.name + "-oracle.log"), signal);
      else await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-single-format-oracle.py"), scenario.format, download], env, join(folder, scenario.name + "-oracle.log"), signal);
    }
    for (const file of [...extra, ...sheetsBcf]) {
      const original = join(output, file), download = join(folder, file);
      assert.ok((await stat(original)).isFile(), `Fresh download missing: ${original}`);
      await rename(original, download);
    }
    if (extra.length) {
      await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), join(folder, extra[0])], env, join(folder, "house-glb.log"), signal);
      await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-world-format-oracle.py"), join(folder, extra[1]), join(folder, extra[2])], env, join(folder, "house-xml.log"), signal);
    }
    if (sheetsBcf.length) await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-exports-oracle.py"), ...sheetsBcf.map(file => join(folder, file))], env, join(folder, "house-sheets-bcf.log"), signal);
    if (scenario.file === houseIfc) pairedExports.add(houseIfc);
    if (scenario.file === houseBcf || sheetsBcf.includes(houseBcf)) pairedExports.add(houseBcf);
    if (pairedExports.size === 2) {
      pairedExports.clear();
      const paths = { ifc: join(folder, houseIfc), bcf: join(folder, houseBcf),
        log: join(folder, "house-bcf-ifc.log"), output: join(folder, "house-paired-receipt.json") };
      const metadata = { sourceCut: options["--source-cut"] ?? null, sourceRoot, componentSha256: sha,
        provenanceSha256: provenanceDigest,
        publicationSha256: createHash("sha256").update(JSON.stringify(receipt)).digest("hex") };
      await recordHousePairV1(paths, metadata, () => run("repo",
        ifcOracleArgsV1(options["--ifc-reader"], join(ticket, "bim-house-paired-oracle.py"), paths.bcf, paths.ifc),
        env, paths.log, signal), recheckPublication, signal);
    }
  }, options.scenarios, {
    keepGoing: options.keepGoing,
    signal,
    afterScenario: recheckPublication,
  });
  signal.throwIfAborted();
  await verify("publication-after");
  await suite?.verify();
  signal.throwIfAborted();
  const visualManifest = visualReview.length ? JSON.stringify({ status: "pending", checks: visualReview, reports: gapReports }, null, 2) + "\n" : null;
  if (visualManifest) await writeFile(join(folder, "visual-review.json"), visualManifest, { flag: "wx" });
  if (failures.length > 0) {
    await writeFile(join(folder, "failures.json"), JSON.stringify(failures.map(({ scenario, error }) => ({ scenario, message: String(error) })), null, 2) + "\n");
    throw new AggregateError(failures.map(({ error }) => error), "Failed BIM scenarios " + failures.map(({ scenario }) => scenario).join(", ") + ". Evidence " + folder);
  }

  if (options.pagesFull) assert.ok(visualManifest, "Full Pages acceptance requires pending visual evidence");
  const plannedScenarios = options.scenarios.map(row => row.name);
  let proof;
  if (options["--candidate-pin"] && options["--source-cut"] && visualManifest && hasFullPagesBrowserCoverage(plannedScenarios)) {
    assert.ok(suite, "Complete Pages proof requires a captured browser acceptance suite");
    const sha256 = value => createHash("sha256").update(value).digest("hex");
    proof = pagesBrowserProofV1({
      candidateSha256: options["--candidate-pin"], sourceCut: options["--source-cut"], componentSha256: sha,
      provenanceSha256: provenanceDigest, releaseSha256: sha256(release.text),
      visualManifestSha256: sha256(visualManifest), suiteSha256: suite.digest, scenarios: plannedScenarios,
    });
    assert.equal(typeof onPublish,"function","A held browser proof publication scope is required");
    const bytes=Buffer.from(JSON.stringify(proof,null,2)+"\n");
    const {verifyPagesPendingVisualV1}=await import("./bim-pages-visual-verdict.mjs");
    const verifyEvidence=async()=>{await recheckPublication();await verifyPagesPendingVisualV1({evidenceDir:folder,candidateSha256:options["--candidate-pin"],browserProofBytes:bytes,signal});};
    onPublish(await publishBimProofV1(join(folder,"pages-browser-proof.json"),bytes,verifyEvidence,signal));
  }
  return { folder, proof, visualCount: visualReview.length };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2)).catch(error => { console.error(error); process.exitCode = 1; });
