import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { createWriteStream, existsSync, readdirSync } from "node:fs";
import { mkdir, readFile, rename, stat, writeFile } from "node:fs/promises";
import { isAbsolute, join, resolve, win32 } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { closedCargoWorkspaceSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

export function argumentsV1(args) {
  const values = { sources: [], sourcePins: new Map(), scenarios: [], worldFormats: false, houseSheetsBcf: false };
  for (let i = 0; i < args.length; i++) {
    const key = args[i];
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
      const scenario = scenariosV1.find(row => row.name === value);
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
      assert.ok(["--source-root", "--source-cut", "--publication", "--provenance", "--component-sha256", "--url", "--site", "--ifc-reader", "--house-isolated", "--gbxml-diagnostics", "--surface-probe"].includes(key), `Unknown option ${key}`);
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
  if (values["--ifc-reader"] !== undefined) assert.equal(values["--ifc-reader"], "installed", "Unknown IFC reader");
  if (values["--surface-probe"] !== undefined) assert.equal(values["--surface-probe"], "on", "Unknown surface probe mode");
  values.sources = [...new Set(values.sources)];
  assert.ok(values.sources.length > 0 && values.sources.every(path => !isAbsolute(path) && !win32.isAbsolute(path) && path.split("/").every(part => part && part !== "." && part !== "..")), "Provide relative source paths");
  if (values.scenarios.length === 0) values.scenarios.push(...scenariosV1);
  assert.ok(!values.worldFormats || values.scenarios.some(row => row.name === "house"), "World formats require the House scenario");
  const isolated = values["--house-isolated"];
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
  ...["gaps-editing", "gaps-views", "gaps-groups", "gaps-annotations", "gaps-files", "gaps-large-ifc"].map(name => ({ name, group: name, example: "house", script: "bim-acceptance-gaps.ts", ...(name === "gaps-files" ? { file: "Groups-And-Notes.ifc", ifcOracle: "bim-gaps-ifc.py" } : {}) })),
];

export const houseExportPhasesV1 = [["ifc", "Family-House.ifc"], ["glb", "Family-House.glb"], ["gbxml", "Family-House.gbxml"], ["svg", "Family-House.svg"], ["bcf", "Family-House.bcfzip"], ["pdf", "Family-House-sheets.pdf"]].map(([format, file]) => ({ name: "house-" + format, example: "house", format, file, oracle: "house" }));

export function scenarioEnvironmentV1(env, sha, scenario, worldFormats = false, houseSheetsBcf = false, gbxmlDiagnostics = undefined) {
  const houseWorld = worldFormats && scenario.name === "house";
  const hasGbxml = scenario.format === "gbxml" || houseWorld;
  const observe = gbxmlDiagnostics === "observe" && scenario.name === "house-gbxml" && scenario.format === "gbxml" && !worldFormats;
  const clean = Object.fromEntries(Object.entries(env).filter(([key]) => !["BIM_SMOKE_GUEST_DIAGNOSTICS", "BIM_SMOKE_GUEST_CONSOLE", "BIM_SMOKE_GBXML_GUARD", "BIM_SMOKE_GBXML_PROCESS"].includes(key)));
  return { ...clean, BIM_SMOKE_HOUSE_FORMAT: scenario.format ?? "", BIM_SMOKE_COMPONENT_SHA256: sha, BIM_SMOKE_EXAMPLE: scenario.example, BIM_SMOKE_VIEWER_ONLY: scenario.viewer ? "1" : "0", BIM_SMOKE_EDIT_DEMO: scenario.edit ? "1" : "0", BIM_SMOKE_ARCHIVE: scenario.edit ? "1" : "0", BIM_SMOKE_VERIFY_CAMERA: scenario.edit ? "1" : "0", BIM_SMOKE_TRACE: "1", ...(hasGbxml ? { BIM_SMOKE_GUEST_DIAGNOSTICS: observe ? "1" : "0", BIM_SMOKE_GBXML_GUARD: "1" } : {}), ...(observe ? { BIM_SMOKE_GUEST_CONSOLE: "observe", BIM_SMOKE_GBXML_PROCESS: "1" } : {}), BIM_SMOKE_ACTOR_RING: "0", BIM_SMOKE_REPLAY: "0", BIM_SMOKE_WORLD_FORMATS: houseWorld ? "1" : "0", BIM_SMOKE_HOUSE_SHEETS_BCF: houseSheetsBcf && scenario.name === "house" ? "1" : "0", ...(scenario.group ? { BIM_SMOKE_GROUP: scenario.group } : {}) };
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

export function acceptanceEvidenceV1(folder, scenarios) {
  return `Acceptance passed; scenarios: ${scenarios.map(scenario => scenario.name).join(", ")}; evidence: ${folder}`;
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

export async function run(command, args, env, log) {
  if (command === "repo") ({ args, env } = acceptanceRuntimeV1(args, { ...env, SEMIO_TOOL_PYTHON: managedPythonV1() ?? env.SEMIO_TOOL_PYTHON }));
  console.log(`Starting ${log}`);
  const stream = createWriteStream(log, { flags: "wx" });
  const child = spawn(command, args, { cwd: process.cwd(), env, stdio: ["ignore", "pipe", "pipe"] });
  const interrupt = () => child.kill("SIGINT");
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  for (const [source, target] of [[child.stdout, process.stdout], [child.stderr, process.stderr]]) {
    source.on("data", chunk => { target.write(chunk); stream.write(chunk); });
  }
  try {
    const status = await new Promise((resolve, reject) => { child.once("error", reject); child.once("close", (code, signal) => resolve({ code, signal })); });
    await new Promise((resolve, reject) => stream.end(error => error ? reject(error) : resolve()));
    assert.equal(status.code, 0, `${command} failed: ${JSON.stringify(status)}`);
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", interrupt);
    stream.destroy();
  }
}

async function json(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(10000), cache: "no-store" });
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

export async function main(args) {
  const options = argumentsV1(args);
  const controller = new AbortController();
  const interrupt = () => controller.abort(new Error("Acceptance interrupted"));
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  let site;
  try {
    if (options["--site"]) {
      const host = await import(pathToFileURL(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
      assert.ok((await stat(options["--site"])).isDirectory(), "Static site directory required");
      site = { ...await host.serveStaticSite(options["--site"]), close: host.closeStaticSite };
      options.home = site.origin;
    }
    if (!options["--source-cut"]) return await runAcceptanceV1(options, controller.signal);
    const workspace = process.cwd();
    const module = await import(pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
    return await withAcceptanceSourceCutV1(workspace, options["--source-root"], options["--source-cut"], controller.signal, module.withExistingCheckoutSnapshotV1, () => runAcceptanceV1(options, controller.signal));
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", interrupt);
    if (site) await site.close(site.server);
  }
}

async function runAcceptanceV1(options, signal) {
  const { home } = options;
  const moduleUrl = new URL("/🔌️plugin-modules/🏬️bim/", home);
  const sourceRoot = options["--source-root"], provenance = options["--provenance"];
  assert.ok((await stat(sourceRoot)).isDirectory());
  assert.ok((await stat(provenance)).isFile());
  const compiler = JSON.parse(await readFile(provenance, "utf8"));
  const sha = options["--component-sha256"];
  const inputs = provenanceInputsV1(compiler, sourceRoot, options.sources);
  verifyBimCompilerArtifactV1(compiler, sha);
  const sourceDigests = await verifySourceDigestsV1(sourceRoot, inputs, options.sourcePins);
  const publicationModule = await publicationModuleV1(process.cwd(), options);
  const folder = join(generated, `acceptance-${Date.now()}-${Math.random().toString(16).slice(2, 10)}`);
  await mkdir(generated, { recursive: true });
  await mkdir(folder, { recursive: false });
  const cleanEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("BIM_")));
  const env = { ...cleanEnv, BIM_SMOKE_URL: home, BIM_SOURCE_ROOT: sourceRoot, BIM_NATIVE_PROVENANCE: provenance, BIM_PUBLICATION_MODULE: publicationModule, BIM_VERIFY_CORES: "1", BIM_STATIC_CORES: options["--publication"] === "release" ? "1" : "0", BIM_REQUIRE_CURRENT: "1", PYTHONDONTWRITEBYTECODE: "1" };
  const verify = name => run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "verify-bim-publication.ts"), ...options.sources], env, join(folder, name + ".log"));
  signal.throwIfAborted();
  await verify("publication-before");
  signal.throwIfAborted();
  const receipt = await json(new URL("🧾️receipt.json", moduleUrl));
  assert.equal(receipt.wasmSha256, sha, "Served component does not match the requested run");
  const manifest = await json(new URL("🔣️.json", moduleUrl));
  const localManifest = JSON.parse(await readFile(join(publicationModule, "🔣️.json"), "utf8"));
  assert.deepEqual(manifest, localManifest, "Served manifest differs from publication");
  validateManifestV1(manifest);
  await writeFile(join(folder, "receipt.json"), JSON.stringify(receipt, null, 2) + "\n");
  await writeFile(join(folder, "source-inputs.json"), JSON.stringify(Object.fromEntries(sourceDigests), null, 2) + "\n");
  await writeFile(join(folder, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
  const pairedExports = new Set();
  const houseIfc = "Family-House.ifc", houseBcf = "Family-House.bcfzip";
  const failures = await runScenariosV1(async scenario => {
    const extra = options.worldFormats && scenario.name === "house" ? ["Family-House.glb", "Family-House.gbxml", "Family-House.svg"] : [];
    const sheetsBcf = options.houseSheetsBcf && scenario.name === "house" ? ["Family-House.bcfzip", "Family-House-sheets.pdf"] : [];
    const output = await scenarioOutputV1(folder, scenario);
    const original = scenario.file && join(output, scenario.file);
    const smokeEnv = scenarioEnvironmentV1({ ...env, BIM_SMOKE_OUTPUT_DIR: output }, sha, scenario, options.worldFormats, options.houseSheetsBcf, options["--gbxml-diagnostics"]);
    if (options["--surface-probe"] === "on") smokeEnv.BIM_SMOKE_SURFACE_PROBE = "1";
    await run("repo", ["capacity", "run", `--memory=${scenario.memory ?? 3072}`, "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(ticket, scenario.script ?? "bim-browser-smoke.ts")], smokeEnv, join(folder, scenario.name + ".log"));
    if (original) {
      assert.ok((await stat(original)).isFile(), `Fresh download missing: ${original}`);
      const download = join(folder, scenario.file);
      await rename(original, download);
      if (!scenario.format || scenario.format === "ifc") await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, scenario.ifcOracle ?? "bim-ifc-oracle.py"), download, ...(scenario.oracle ? [scenario.oracle] : [])), env, join(folder, scenario.name + "-ifc.log"));
      else if (scenario.format === "glb") await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), download], env, join(folder, scenario.name + "-oracle.log"));
      else await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-single-format-oracle.py"), scenario.format, download], env, join(folder, scenario.name + "-oracle.log"));
    }
    for (const file of [...extra, ...sheetsBcf]) {
      const original = join(output, file), download = join(folder, file);
      assert.ok((await stat(original)).isFile(), `Fresh download missing: ${original}`);
      await rename(original, download);
    }
    if (extra.length) {
      await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), join(folder, extra[0])], env, join(folder, "house-glb.log"));
      await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-world-format-oracle.py"), join(folder, extra[1]), join(folder, extra[2])], env, join(folder, "house-xml.log"));
    }
    if (sheetsBcf.length) await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-exports-oracle.py"), ...sheetsBcf.map(file => join(folder, file))], env, join(folder, "house-sheets-bcf.log"));
    if (scenario.file === houseIfc) pairedExports.add(houseIfc);
    if (scenario.file === houseBcf || sheetsBcf.includes(houseBcf)) pairedExports.add(houseBcf);
    if (pairedExports.size === 2) {
      pairedExports.clear();
      await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, "bcf-ifc-membership-oracle.py"), join(folder, houseIfc), join(folder, houseBcf)), env, join(folder, "house-bcf-ifc.log"));
    }
  }, options.scenarios, {
    keepGoing: options.keepGoing,
    signal,
    afterScenario: async () => {
      assert.deepEqual(await json(new URL("🧾️receipt.json", moduleUrl)), receipt, "Publication changed during acceptance");
      assert.deepEqual(await json(new URL("🔣️.json", moduleUrl)), manifest, "Manifest changed during acceptance");
    },
  });
  signal.throwIfAborted();
  await verify("publication-after");
  signal.throwIfAborted();
  if (failures.length > 0) {
    await writeFile(join(folder, "failures.json"), JSON.stringify(failures.map(({ scenario, error }) => ({ scenario, message: String(error) })), null, 2) + "\n");
    throw new AggregateError(failures.map(({ error }) => error), "Failed BIM scenarios " + failures.map(({ scenario }) => scenario).join(", ") + ". Evidence " + folder);
  }
  console.log(acceptanceEvidenceV1(folder, options.scenarios));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2)).catch(error => { console.error(error); process.exitCode = 1; });
