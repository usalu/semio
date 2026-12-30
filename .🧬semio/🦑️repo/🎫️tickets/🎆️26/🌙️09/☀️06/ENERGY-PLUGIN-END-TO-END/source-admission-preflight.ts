import {readFile} from "node:fs/promises";
import {dirname,relative,resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};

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

const root=resolve(process.argv[2]??".");
const scopes=process.argv.slice(3);
const tests=process.env.SEMIO_SOURCE_PREFLIGHT_TESTS==="1";
const integration=process.env.SEMIO_SOURCE_PREFLIGHT_TEST_TARGET;
const roots=process.env.SEMIO_SOURCE_PREFLIGHT_ROOTS?.split(",").filter(Boolean)??[];
const paths=new Set<string>();
for(const scope of scopes) {
  const directory=resolve(root,scope);
  for await (const path of new Bun.Glob("**/Cargo.toml").scan({cwd:directory})) paths.add(resolve(directory,path));
}
const manifestCache=new Map<string,Manifest>();
const readManifest=async(path:string):Promise<Manifest>=>{
  if(manifestCache.has(path))return manifestCache.get(path)!;
  const parsed=Bun.TOML.parse(await readFile(path,"utf8")) as Manifest;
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
      try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
    },{manifestDirectory:directory,generated(){},compilerGenerated(){}},analysis,false);
    const counts=rustSourceCountsV1(inputs);
    const exceeded=counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||
      counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files;
    observed.push({name:manifest.package.name,path:relative(root,path),counts,maximum,exceeded});
  }catch(error){
    observed.push({name:manifest.package.name,path:relative(root,path),error:(error as Error).message});
  }
}
const failures=observed.filter(row=>row.exceeded||row.error);
const nearest=observed.filter(row=>row.counts).sort((a,b)=>b.counts!.bytes-a.counts!.bytes).slice(0,12);
console.log(JSON.stringify({scanned:observed.length,failures,nearest},null,2));
if(failures.length||!observed.length) process.exitCode=1;
