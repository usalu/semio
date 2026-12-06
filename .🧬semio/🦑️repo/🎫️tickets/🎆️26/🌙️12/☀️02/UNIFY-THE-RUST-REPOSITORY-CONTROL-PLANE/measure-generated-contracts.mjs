import {existsSync, lstatSync, readFileSync} from "node:fs";
import {join, relative, isAbsolute, posix} from "node:path";
import {pathToFileURL} from "node:url";
import {performance} from "node:perf_hooks";
import {createHash} from "node:crypto";

const [root, corpusPath, ...sources] = process.argv.slice(2);
const build = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const inference = build + "/🕸️graph/📥️inference";
const admission = JSON.parse(readFileSync(join(root, build, "🧬️schema/🚪️admission.json")));
const {paths, expected} = JSON.parse(readFileSync(corpusPath));
const contracts = JSON.parse(readFileSync(join(root, build, "../🔣️taxonomy.json"))).generatorContracts;
const buildPath = value => value.replaceAll(String.fromCharCode(92), "/");
const pathsOnDisk = paths.map(path => join(root, path));

const variants = await Promise.all(sources.map(async source => {
 const owner = readFileSync(join(source, inference, "🔎️owner-discovery/🟨️.mjs"), "utf8");
 const reads = await import(pathToFileURL(join(source, inference, "📜️contract-reads/🟨️.mjs")).href);
 const declarations = owner.slice(owner.indexOf("const UNSAFE_GENERATED_PATH_V1"), owner.indexOf("/** 🧵️ Shares observed DFS"));
 if (!declarations.includes("export function readBuildGeneratedCompileOutputV1")) throw Error("resolver missing");
 const ports = {join, relative, isAbsolute, posix, buildPath, existsSync, lstatSync, readPhysicalSource:readFileSync,
   ownerAdmissionSchema:admission, PROJECT_BASENAME:"📋️project.json", ...reads};
 const resolve = new Function(...Object.keys(ports), declarations.replace("export function", "function") + "return readBuildGeneratedCompileOutputV1;")(...Object.values(ports));
 const run = (onRead) => {
  const {view} = reads.trackGeneratorContractsV1(contracts, onRead);
  return pathsOnDisk.map(path => {
   try { return resolve(path, root, view)?.output ?? null; }
   catch (error) { return error.message.startsWith("Canonical generated import path required") ? "unsafe" : error.message; }
  });
 };
 const rows = createHash("sha256");
 let facts = 0;
 if (JSON.stringify(run((segments,fact) => { rows.update(JSON.stringify([segments,fact])); facts++; })) !== JSON.stringify(expected)) throw Error("physical workload differs from Python oracle: " + source);
 return {source, run, sample:[], cpu:[], facts, digest:rows.digest("hex")};
}));
if (!variants.every(variant => variant.digest === variants[0].digest)) throw Error("changed tracked property or selection facts");
for (let pair = 0; pair < 14; pair++) {
 for (const {run, sample, cpu} of pair % 2 === 0 ? variants : [...variants].reverse()) {
  const start = performance.now(), cpuStart = process.cpuUsage();
  for (let round = 0; round < 8; round++) run();
  const elapsed = process.cpuUsage(cpuStart);
  sample.push((performance.now() - start) / 8);
  cpu.push((elapsed.user + elapsed.system) / 8000);
 }
}
console.log(JSON.stringify({queries:paths.length,unresolved:expected.filter(value=>value===null).length,variants:variants.map(({source,sample,cpu,facts,digest})=>({source,sample,cpu,facts,digest}))}));
