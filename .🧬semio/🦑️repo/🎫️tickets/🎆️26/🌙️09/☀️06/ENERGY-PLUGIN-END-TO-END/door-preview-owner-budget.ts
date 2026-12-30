import {readFile} from "node:fs/promises";
import {dirname,relative} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
import {applyPatch, parsePatch} from "diff";
import {basename, isAbsolute, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";

const checkout = process.cwd();
const sources = new Map<string, string>();

function sourcePath(name: string): string {
  const path = resolve(checkout, name);
  if (isAbsolute(name) || name.split(/[\\/]/u).includes("..") || path.length > 256) throw Error(`Invalid draft path ${name}`);
  return path;
}

async function source(files: Map<string, string>, name: string): Promise<string> {
  return files.get(name) ?? Bun.file(sourcePath(name)).text();
}

async function applyStructural(files: Map<string, string>, patch: string): Promise<void> {
  for (const update of patch.split("\n*** Update File: ").slice(1)) {
    const [name, ...lines] = update.split("\n");
    const current = (await source(files, name!)).split("\n");
    let cursor = 0;
    for (let index = 0; index < lines.length;) {
      if (lines[index]?.startsWith("*** End Patch") || lines[index] === "") break;
      if (lines[index++] !== "@@") throw Error(`No hunk marker in ${name}`);
      const before: string[] = [], after: string[] = [];
      while (lines[index] !== undefined && /^[ +\-]/u.test(lines[index]!)) {
        const line = lines[index++]!;
        if (line[0] !== "+") before.push(line.slice(1));
        if (line[0] !== "-") after.push(line.slice(1));
      }
      const start = current.findIndex((value, index) => index >= cursor && value === before[0] && before.every((line, offset) => current[index + offset] === line));
      if (start < 0) throw Error(`Structural context changed in ${name}: ${before[0]}`);
      current.splice(start, before.length, ...after);
      cursor = start + after.length;
    }
    files.set(name!, current.join("\n"));
  }
}

for (const path of process.argv.slice(2)) {
  const draft = await Bun.file(path).text();
  const current = new Map(sources);
  if (draft.startsWith("*** Begin Patch")) {
    await applyStructural(current, draft);
  } else {
    for (const patch of parsePatch(draft)) {
      const name = patch.newFileName?.replace(/^b\//u, "");
      if (!name || !patch.oldFileName || name === "/dev/null") throw Error("A coordinated draft cannot remove a path");
      const creating = patch.oldFileName === "/dev/null";
      if (creating && (current.has(name) || await Bun.file(sourcePath(name)).exists())) throw Error(`New path is already present: ${name}`);
      if (!creating && patch.oldFileName.replace(/^a\//u, "") !== name) throw Error(`A coordinated draft cannot move ${name}`);
      const updated = applyPatch(creating ? "" : await source(current, name), patch, {fuzzFactor: 0});
      if (updated === false) throw Error(`${basename(path)} does not match the assembled source in ${name}`);
      current.set(name, updated);
    }
  }
  for (const [file, text] of current) sources.set(file, text);
  console.log(`Matched ${basename(path)}`);
}

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
let rust = 0;
let knownGrammarGaps = 0;
function grammarErrors(source: string): Map<string, string> {
  const tree = parser.parse(source).rootNode;
  const lines = source.split("\n");
  const errors = new Map<string, string>();
  function inspect(node: typeof tree): void {
    if (node.type === "ERROR" || node.isMissing()) {
      const {row, column} = node.startPosition;
      const description = `${column + 1} ${node.type} ${node.text.slice(0, 100)}`;
      errors.set(`${description}\n${lines[row] ?? ""}`, `${row + 1}:${description}`);
    }
    for (const child of node.children) if (child.hasError() || child.isMissing()) inspect(child);
  }
  if (tree.hasError()) inspect(tree);
  return errors;
}

for (const [file, contents] of sources) {
  if (!file.endsWith(".rs")) continue;
  const errors = grammarErrors(contents);
  if (errors.size > 0) {
    const original = Bun.file(sourcePath(file));
    const baseline = await original.exists() ? grammarErrors(await original.text()) : new Map();
    const introduced = [...errors].filter(([key]) => !baseline.has(key)).map(([, location]) => location);
    if (introduced.length) throw Error(`New Rust syntax diagnostics in assembled draft ${file}\n${introduced.join("\n")}`);
    knownGrammarGaps += errors.size;
  }
  rust++;
}
console.log(`${sources.size} assembled files, ${rust} Rust syntax trees, ${knownGrammarGaps} existing parser diagnostics. No product files were written.`);


const overlayRead=async(path:string)=>{const item=sources.get(relative(checkout,path));return item===undefined?readFile(path):Buffer.from(item)};

type Pin = string|{package?:string;workspace?:boolean;path?:string};
type Section = {dependencies?: Record<string,Pin>; "build-dependencies"?: Record<string,Pin>};
type Manifest = Section & {
  package?: {name?: string; workspace?:string; metadata?: {semio?: {"rust-source-boundary"?: {maxSourceBytes?: number; maxSourceFiles?: number; maxActiveLines?: number}}}};
  workspace?: Section;
  target?: Record<string,Section>;
  lib?: {name?: string; path?: string; "proc-macro"?: boolean};
  test?: Array<{name: string; path: string}>;
  features?: Record<string, string[]>;
};

const root=checkout;
const scopes=['✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine','✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any'];
const tests=process.env.SEMIO_SOURCE_PREFLIGHT_TESTS==="1";
const integration=process.env.SEMIO_SOURCE_PREFLIGHT_TEST_TARGET;
const roots=process.env.SEMIO_SOURCE_PREFLIGHT_ROOTS?.split(",").filter(Boolean)??[];
const paths=new Set<string>();
for(const path of sources.keys())if(path.endsWith("/Cargo.toml"))paths.add(resolve(root,path));
for(const scope of scopes) {
  const directory=resolve(root,scope);
  for await (const path of new Bun.Glob("**/Cargo.toml").scan({cwd:directory})) paths.add(resolve(directory,path));
}
const manifestCache=new Map<string,Manifest>();
const readManifest=async(path:string):Promise<Manifest>=>{
  if(manifestCache.has(path))return manifestCache.get(path)!;
  const parsed=Bun.TOML.parse((await overlayRead(path)).toString("utf8")) as Manifest;
  manifestCache.set(path,parsed);
  return parsed;
};
const workspaceOf=async(path:string,manifest:Manifest):Promise<string>=>{
  if(manifest.package?.workspace)return resolve(dirname(path),manifest.package.workspace,"Cargo.toml");
  for(let folder=dirname(path);folder!==dirname(folder);folder=dirname(folder)){
    const candidate=resolve(folder,"Cargo.toml");
    if(await Bun.file(candidate).exists()&&(await readManifest(candidate)).workspace)return candidate;
  }
  return path;
};
const selected=new Set<string>();
if(roots.length){
  const pending:string[]=[];
  for(const path of paths)if(roots.includes((await readManifest(path)).package?.name??""))pending.push(path);
  if(pending.length!==roots.length)throw Error("Expected one manifest for every selected root package");
  while(pending.length){
    const path=pending.pop()!;
    if(selected.has(path))continue;
    selected.add(path);
    const manifest=await readManifest(path),workspace=await workspaceOf(path,manifest);
    const defaults=(await readManifest(workspace)).workspace?.dependencies??{};
    for(const section of [manifest,...Object.values(manifest.target??{})]){
      for(const [name,pin] of [...Object.entries(section.dependencies??{}),...Object.entries(section["build-dependencies"]??{})]){
        if(typeof pin==="string")continue;
        const effective=pin.workspace?defaults[name]:pin;
        if(typeof effective==="object"&&effective.path)pending.push(resolve(dirname(pin.workspace?workspace:path),effective.path,"Cargo.toml"));
      }
    }
  }
}
const analysis=createRustSourceAnalysisV1();
const limits=policy.storage.sourceBoundary;
const observed=[];
for(const path of [...(selected.size?selected:paths)].sort()) {
  const manifest=await readManifest(path);
  const entry=integration?manifest.test?.find(test=>test.name===integration)?.path:manifest.lib?.path;
  if(!entry||!manifest.package?.name) continue;
  const maximum=effectiveCargoSourceBoundaryV1(limits as Parameters<typeof effectiveCargoSourceBoundaryV1>[0],manifest.package.metadata?.semio?.["rust-source-boundary"],
    {manifest:relative(root,path).split("\\").join("/"),packageName:manifest.package.name,target:integration??manifest.lib?.name??manifest.package.name.replaceAll("-","_"),kind:tests||integration?"test":manifest.lib?.["proc-macro"]?"proc-macro":"library"});
  const features=new Set<string>();
  const pending=manifest.features?.default?["default"]:[];
  while(pending.length){
    const feature=pending.pop()!;
    if(features.has(feature)||!(feature in (manifest.features??{}))) continue;
    features.add(feature);
    pending.push(...manifest.features![feature]!.filter(value=>!value.includes("/")&&!value.includes(":")));
  }
  const target=tests||integration||manifest.lib?.["proc-macro"]
    ?["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","proc_macro"]
    :["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_vendor=unknown","target_pointer_width=32"];
  const cfg=[...target,...(tests||integration?["test","debug_assertions"]:[]),"target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(size=>"target_has_atomic="+size),...[...features].map(feature=>"feature="+feature)];
  const directory=dirname(path);
  try{
    const inputs=await readRustSourceClosureV1([resolve(directory,entry)],root,cfg,async path=>{
      try{return await overlayRead(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
    },{manifestDirectory:directory,generated(){},compilerGenerated(){}},analysis,false);
    const counts=rustSourceCountsV1(inputs);
    const exceeded=counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||
      counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files;
    observed.push({name:manifest.package.name,path:relative(root,path),counts,maximum,exceeded});
  }catch(error){
    observed.push({name:manifest.package.name,path:relative(root,path),error:(error as Error).message});
  }
}
console.log('PREVIEW_OWNER',JSON.stringify(observed.find(row=>row.name==='semio-s-artifact-energy-model-editor-preview')));
console.log('FILE_TRANSFER_OWNER',JSON.stringify(observed.find(row=>row.name==='semio-s-artifact-energy-model-editor-file-transfer')));
console.log('CENSUS_OWNER',JSON.stringify(observed.find(row=>row.name==='semio-s-artifact-energy-model-opening-census')));
const failures=observed.filter(row=>row.exceeded||row.error);
const nearest=observed.filter(row=>row.counts).sort((a,b)=>b.counts!.bytes-a.counts!.bytes).slice(0,12);
console.log(JSON.stringify({scanned:observed.length,failures,nearest},null,2));
if(failures.length||!observed.length) process.exitCode=1;
