import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { createWriteStream } from "node:fs";
import { mkdir, readFile, rename, stat } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export function argumentsV1(args) {
  const values = { sources: [], scenarios: [] };
  for (let i = 0; i < args.length; i++) {
    const key = args[i], value = args[++i];
    assert.ok(value && !value.startsWith("--"), `Missing value for ${key}`);
    if (key === "--source") values.sources.push(value);
    else if (key === "--scenario") {
      const scenario = scenariosV1.find(row => row.name === value);
      assert.ok(scenario, `Unknown scenario ${value}`);
      assert.ok(!values.scenarios.includes(scenario), `Duplicate scenario ${value}`);
      values.scenarios.push(scenario);
    }
    else {
      assert.ok(["--source-root", "--provenance", "--component-sha256"].includes(key), `Unknown option ${key}`);
      assert.equal(values[key], undefined, `Duplicate option ${key}`);
      values[key] = value;
    }
  }
  assert.ok(isAbsolute(values["--source-root"] || ""), "An absolute pinned source root is required");
  assert.ok(isAbsolute(values["--provenance"] || ""), "An absolute run provenance path is required");
  assert.match(values["--component-sha256"] || "", /^[a-f0-9]{64}$/u);
  assert.ok(values.sources.length > 0 && values.sources.every(path => !isAbsolute(path) && !path.split(/[\\/]/u).includes("..")), "Provide relative source paths");
  if (values.scenarios.length === 0) values.scenarios.push(...scenariosV1);
  return values;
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
      const absolute = (native.strings[path] ?? path).replaceAll("\\", "/");
      const root = sourceRoot.replaceAll("\\", "/");
      const suffix = absolute.split(/\/s\/bim-[^/]+\//u)[1] ?? (absolute.startsWith(root + "/") ? absolute.slice(root.length + 1) : "");
      hashes.get(suffix)?.add(sha);
    }
  }
  for (const [path, candidates] of hashes) assert.equal(candidates.size, 1, `No unique WASM compiler input for ${path}`);
  return hashes;
}

export const scenariosV1 = [
  { name: "house-viewer", example: "house", viewer: true },
  { name: "house", example: "house", file: "Family-House.ifc", oracle: "house" },
  { name: "office", example: "office", file: "Office-Building.ifc", oracle: "office" },
  { name: "demo-edited", example: "demo", edit: true, file: "Demo-Audit-42.ifc", oracle: "demoEdited", memory: 2048 },
];

export function scenarioEnvironmentV1(env, sha, scenario) {
  return { ...env, BIM_SMOKE_COMPONENT_SHA256: sha, BIM_SMOKE_EXAMPLE: scenario.example, BIM_SMOKE_VIEWER_ONLY: scenario.viewer ? "1" : "0", BIM_SMOKE_EDIT_DEMO: scenario.edit ? "1" : "0", BIM_SMOKE_ARCHIVE: scenario.edit ? "1" : "0", BIM_SMOKE_VERIFY_CAMERA: scenario.edit ? "1" : "0", BIM_SMOKE_TRACE: "1", BIM_SMOKE_ACTOR_RING: "0", BIM_SMOKE_REPLAY: "0" };
}

export async function runScenariosV1(runScenario, scenarios = scenariosV1) {
  for (const scenario of scenarios) await runScenario(scenario);
}

export function acceptanceEvidenceV1(folder, scenarios) {
  return `Acceptance passed; scenarios: ${scenarios.map(scenario => scenario.name).join(", ")}; evidence: ${folder}`;
}

const ticket = fileURLToPath(new URL(".", import.meta.url));
const generated = join(ticket, "🗑️generated");
const home = "http://127.0.0.1:6307";
const moduleUrl = new URL("/🔌️plugin-modules/🏬️bim/", home);

async function run(command, args, env, log) {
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

export async function main(args) {
  const options = argumentsV1(args);
  const sourceRoot = options["--source-root"], provenance = options["--provenance"];
  assert.ok((await stat(sourceRoot)).isDirectory());
  assert.ok((await stat(provenance)).isFile());
  const inputs = provenanceInputsV1(JSON.parse(await readFile(provenance, "utf8")), sourceRoot, options.sources);
  for (const [path, hashes] of inputs) {
    const actual = createHash("sha256").update(await readFile(resolve(sourceRoot, path))).digest("hex");
    assert.ok(hashes.has(actual), `Compiler provenance differs from pinned source: ${path}`);
  }
  const sha = options["--component-sha256"];
  const folder = join(generated, `acceptance-${Date.now()}-${Math.random().toString(16).slice(2, 10)}`);
  await mkdir(generated, { recursive: true });
  await mkdir(folder, { recursive: false });
  const cleanEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("BIM_")));
  const env = { ...cleanEnv, BIM_SMOKE_URL: home, BIM_SOURCE_ROOT: sourceRoot, BIM_NATIVE_PROVENANCE: provenance, BIM_VERIFY_CORES: "1", BIM_REQUIRE_CURRENT: "1" };
  const verify = name => run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "verify-bim-publication.ts"), ...options.sources], env, join(folder, name + ".log"));
  await verify("publication-before");
  const receipt = await json(new URL("🧾️receipt.json", moduleUrl));
  assert.equal(receipt.wasmSha256, sha, "Served component does not match the requested run");
  const manifest = await json(new URL("🔣️.json", moduleUrl));
  const localManifest = JSON.parse(await readFile(resolve(".cache/b/p/m/browser/prototype/modules/🏬️bim/🔣️.json"), "utf8"));
  assert.deepEqual(manifest, localManifest, "Served manifest differs from publication");
  validateManifestV1(manifest);
  await runScenariosV1(async scenario => {
    const original = scenario.file && join(generated, scenario.file);
    if (original) {
      try { await rename(original, join(folder, `previous-${scenario.file}`)); }
      catch (error) { if (error.code !== "ENOENT") throw error; }
    }
    const smokeEnv = scenarioEnvironmentV1(env, sha, scenario);
    await run("repo", ["capacity", "run", `--memory=${scenario.memory ?? 3072}`, "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(ticket, "bim-browser-smoke.ts")], smokeEnv, join(folder, scenario.name + ".log"));
    if (original) {
      assert.ok((await stat(original)).isFile(), `Fresh download missing: ${original}`);
      const download = join(folder, scenario.file);
      await rename(original, download);
      await run("repo", ["tools", "exec", "uv", "--", "run", "--offline", "--no-project", "--python", "3.12", "--with", "ifcopenshell==0.8.4.post1", "python", join(ticket, "bim-ifc-oracle.py"), download, scenario.oracle], env, join(folder, scenario.name + "-ifc.log"));
    }
    assert.deepEqual(await json(new URL("🧾️receipt.json", moduleUrl)), receipt, "Publication changed during acceptance");
    assert.deepEqual(await json(new URL("🔣️.json", moduleUrl)), manifest, "Manifest changed during acceptance");
  }, options.scenarios);
  await verify("publication-after");
  console.log(acceptanceEvidenceV1(folder, options.scenarios));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2)).catch(error => { console.error(error); process.exitCode = 1; });
