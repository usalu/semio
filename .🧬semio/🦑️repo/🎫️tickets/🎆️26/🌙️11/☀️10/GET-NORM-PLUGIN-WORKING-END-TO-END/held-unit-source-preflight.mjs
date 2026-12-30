import { readFile } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const runtime = process.cwd();
const [log, sourceCut, rustc, inputRoot = runtime] = process.argv.slice(2);
const root = resolve(inputRoot);
const source = resolve(sourceCut);
const graphLine = (await Bun.file(log).text()).split("\n").find(line => line.startsWith('{"version":1,"units":'));
if (!graphLine) throw Error("No Cargo unit graph in the admitted run output");
const graph = JSON.parse(graphLine);
const { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } = await import(resolve(runtime, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));

const cfgByTarget = new Map();
function compilerCfg(target, assertions, panic, procMacro) {
  const key = JSON.stringify([target, assertions, panic, procMacro]);
  if (!cfgByTarget.has(key)) {
    const args = [rustc, "--print", "cfg", `-Cdebug-assertions=${assertions ? "yes" : "no"}`];
    if (target) args.push("--target", target);
    if (panic) args.push(`-Cpanic=${panic}`);
    if (procMacro) args.push("--crate-type=proc-macro");
    const result = Bun.spawnSync(args);
    if (result.exitCode !== 0) throw Error(new TextDecoder().decode(result.stderr));
    const flags = new TextDecoder().decode(result.stdout).trim().split("\n").map(line =>
      line.replace(/=(".*")$/u, (_, value) => "=" + JSON.parse(value)));
    cfgByTarget.set(key, flags);
  }
  return cfgByTarget.get(key);
}

function live(path) {
  const suffix = relative(source, path);
  if (suffix === ".." || suffix.startsWith(`..${sep}`) || isAbsolute(suffix)) throw Error("Cargo unit path is outside the retained checkout");
  return resolve(root, suffix);
}

const firstParty = graph.units.filter(unit => unit.pkg_id.startsWith("path+"));
if (firstParty.length === 0) throw Error("The retained graph has no first-party units");
let analysis = createRustSourceAnalysisV1();
let checked = 0;
const unresolved = [], deferred = [], boundaryCandidates = [];
const defaultBoundary = { files: 32, bytes: 262144, lines: 4000 };

for (const unit of firstParty) {
  const [packageUrl, identity] = unit.pkg_id.slice(5).split("#");
  const name = identity?.includes("@") ? identity.split("@")[0] : unit.target.name;
  const entry = live(unit.target.src_path);
  const manifestDirectory = live(fileURLToPath(packageUrl));
  const target = unit.platform;
  const cfg = [...compilerCfg(target, unit.profile.debug_assertions, unit.profile.panic, unit.target.kind.includes("proc-macro")), ...unit.features.map(feature => `feature=${feature}`)];
  try {
    const inputs = await readRustSourceClosureV1([entry], root, cfg, async path => {
      try { return await readFile(path); }
      catch (error) { if (error.code === "ENOENT") return null; throw error; }
    }, { manifestDirectory, generated: () => undefined }, analysis);
    const { embedded, ...observed } = rustSourceCountsV1(inputs);
    const exhausted = Object.keys(defaultBoundary).filter(key => observed[key] > defaultBoundary[key]);
    if (exhausted.length) boundaryCandidates.push({ package: name, target, entry: relative(root, entry), observed, exhausted });
  } catch (error) {
    const detail = { package: name, target, entry: relative(root, entry), error: String(error.message ?? error) };
    (error.key === "process.source.generated-needs-compiler" ? deferred : unresolved).push(detail);
  }
  checked += 1;
  if (checked % 64 === 0) analysis = createRustSourceAnalysisV1();
  if (checked % 256 === 0) console.error(`Checked ${checked} of ${firstParty.length} first-party Cargo units`);
}

console.log(JSON.stringify({ checked, unresolved, deferred, defaultBoundary, boundaryCandidates }, null, 2));
if (unresolved.length > 0) process.exitCode = 1;
