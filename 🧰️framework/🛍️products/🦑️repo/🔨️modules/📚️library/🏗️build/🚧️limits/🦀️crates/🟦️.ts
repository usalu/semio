import {existsSync,readdirSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {refuseProcessV1} from "../../../../../../../🔨️modules/🏃️process/📖️texts/🟦️.ts";
import {readLimitsFileV1} from "../📁️inventory/🟦️.ts";
import {limitsTextV1} from "../📖️texts/🟦️.ts";
import caching from "../../../⚡️caching/🔣️policy.json" with {type:"json"};
import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {cargoSourceBoundaryExcessV1,cargoSourceBoundaryPressureV1,cargoSourceBoundaryWarningV1,effectiveCargoSourceBoundaryV1,type CargoSourceBoundaryPolicyV1,type CargoSourceUnitIdentityV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";

/** 🧱️ One compilation entry of a crate with the absolute path of its root file: its library, a binary, its build script, the library built as its own test harness (`lib-test`, cfg `test`), an integration test, an example or a bench (all compiled with cfg `test` or as binaries of the host). */
export type LimitsEntryV1=Readonly<{kind:"lib"|"bin"|"build"|"lib-test"|"test"|"example"|"bench";path:string;target:string;unitKind:CargoSourceUnitIdentityV1["kind"]}>;
/** 🦀️ A crate as the compiler admission sees it: the package, its entries, the boundary that applies (the repository boundary tightened by the crate's own `rust-source-boundary`), the default features and the declared dependencies. */
export type LimitsCrateV1=Readonly<{name:string;manifest:string;entries:readonly LimitsEntryV1[];boundary:CargoSourceBoundaryPolicyV1;ownBoundary:Parameters<typeof effectiveCargoSourceBoundaryV1>[1];features:readonly string[];dependencies:number}>;
/** 📏️ The largest closure of a crate: its active lines, the entry and cfg set that reach them, the source files with theirs (largest first) and every file any entry reads under any set. */
type LimitsPhysicalPeakV1=Readonly<{value:number;entry:string;set:string}>;
type LimitsSourceAxisV1="lines"|"files"|"bytes";
type LimitsSourcePeakV1=LimitsPhysicalPeakV1&Readonly<{limit:number;files?:number;largest?:string}>;
const sourceAxes=["lines","files","bytes"] as const;
export type LimitsClosureV1=Readonly<{lines:number;entry:string;set:string;files:readonly Readonly<{path:string;lines:number}>[];members:ReadonlySet<string>;physical:Readonly<Record<"files"|"bytes",LimitsPhysicalPeakV1>>;source:Readonly<Partial<Record<LimitsSourceAxisV1,LimitsSourcePeakV1>>>;embedded:Readonly<{files:number;bytes:number}>}>;
/** 🔌️ The seams of the crate measurement; tests replace them. */
export type LimitsCratePortsV1=Readonly<{toml?:(text:string)=>unknown;read?:(path:string)=>Promise<Uint8Array|null>;platform?:string;architecture?:string;signal?:AbortSignal;kinds?:readonly LimitsEntryV1["kind"][];deferCompilerGenerated?:boolean}>;

type Table=Readonly<Record<string,unknown>>;
const rules=policy.crate,bunToml=(source:string):unknown=>(globalThis as unknown as {Bun:{TOML:{parse:(text:string)=>unknown}}}).Bun.TOML.parse(source);
const table=(value:unknown):Table=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Table:{};
const posix=(path:string):string=>path.split(sep).join("/");

/** 🛡️ The boundary the gate applies to a crate: the repository boundary of the caching policy, tightened by the crate's own table, through the gate's own resolver. */
export const limitsBoundaryV1=(own:unknown):CargoSourceBoundaryPolicyV1=>effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary as CargoSourceBoundaryPolicyV1,typeof own==="object"&&own!==null?own as CargoSourceBoundaryPolicyV1:null as never);

/** 🧩️ The default features of a package with the features they enable by name, sorted; `dep:` and `crate/feature` entries enable no feature of this package. */
export function limitsDefaultFeaturesV1(features:Table):readonly string[]{
 const found=new Set<string>(),visit=(name:string):void=>{
  if(found.has(name)||!(name in features))return;
  found.add(name);
  for(const next of Array.isArray(features[name])?features[name] as unknown[]:[])if(typeof next==="string"&&!next.includes(":")&&!next.includes("/"))visit(next);
 };
 for(const name of Array.isArray(features.default)?features.default as unknown[]:[])if(typeof name==="string")visit(name);
 found.delete("default");
 return [...found].sort();
}

/** 🦀️ Reads one crate from its manifest: package name, library, binaries and build script that exist, the library as its own test harness and every test, example and bench target (declared, or found in the conventional folders, at most the declared number), boundary, default features and the number of declared dependencies (normal and build). Undefined for a manifest without a package or one that does not parse. */
export function limitsReadCrateV1(root:string,manifest:string,ports:LimitsCratePortsV1={}):LimitsCrateV1|undefined{
 let parsed:Table;
 try{const bytes=readLimitsFileV1(root,manifest,policy.limits.maximumFileBytes);if(bytes===null)return undefined;parsed=table((ports.toml??bunToml)(new TextDecoder().decode(bytes)));}catch{return undefined;}
 const pkg=table(parsed.package),name=pkg.name;
 if(typeof name!=="string"||name==="")return undefined;
 const directory=dirname(manifest),at=(path:string):string=>resolve(root,directory,path),entries:LimitsEntryV1[]=[];
 const add=(kind:LimitsEntryV1["kind"],path:string,target:string,unitKind:LimitsEntryV1["unitKind"]):void=>{
  if(existsSync(path)&&!entries.some(entry=>entry.kind===kind&&entry.target===target&&entry.path===path))entries.push({kind,path,target,unitKind});
 };
 const lib=table(parsed.lib),procMacro=lib["proc-macro"]===true||Array.isArray(lib["crate-type"])&&lib["crate-type"].includes("proc-macro");
 add("lib",at(typeof lib.path==="string"?lib.path:rules.libraryPath),typeof lib.name==="string"?lib.name:name.replaceAll("-","_"),procMacro?"proc-macro":"library");
 for(const bin of Array.isArray(parsed.bin)?parsed.bin as unknown[]:[]){
  const one=table(bin);
  if(typeof one.path==="string")add("bin",at(one.path),typeof one.name==="string"?one.name:name,"binary");
 }
 const defaultBin=at(rules.binaryPath);
 if(!entries.some(entry=>entry.kind==="bin"&&entry.path===defaultBin))add("bin",defaultBin,name,"binary");
 if(pkg.build!==false)add("build",at(typeof pkg.build==="string"?pkg.build:rules.buildPath),"build-script-build","build-script");
 const library=entries.find(entry=>entry.kind==="lib");
 if(library!==undefined&&lib.test!==false)entries.push({...library,kind:"lib-test",unitKind:procMacro?"proc-macro":"test"});
 for(const kind of ["test","example","bench"] as const){
  const unitKind=kind==="example"?"binary":"test";
  for(const target of Array.isArray(parsed[kind])?parsed[kind] as unknown[]:[]){
   const one=table(target);
   if(typeof one.path==="string"&&typeof one.name==="string")add(kind,at(one.path),one.name,unitKind);
  }
  const folder=at(rules.targetFolders[kind]);
  let names:import("node:fs").Dirent[]=[];try{names=readdirSync(folder,{withFileTypes:true});}catch{}
  for(const entry of names.sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0)){
   const flat=entry.isFile()&&entry.name.endsWith(".rs");
   if(!flat&&!entry.isDirectory())continue;
   const path=flat?join(folder,entry.name):join(folder,entry.name,"main.rs");
   if(!entries.some(one=>one.kind===kind&&one.path===path))add(kind,path,flat?entry.name.slice(0,-3):entry.name,unitKind);
  }
 }
 const semio=table(table(pkg.metadata).semio);
 const ownBoundary=table(semio["rust-source-boundary"]) as LimitsCrateV1["ownBoundary"];
 return {name,manifest,entries,ownBoundary,boundary:limitsBoundaryV1(ownBoundary),features:limitsDefaultFeaturesV1(table(parsed.features)),dependencies:Object.keys(table(parsed.dependencies)).length+Object.keys(table(parsed["build-dependencies"])).length};
}

/** 🎯️ The crates whose manifest sits at a path or in one of its ancestor folders (a declared manifest folder below each ancestor counts, the layout of this repository keeps `Cargo.toml` in `📦️packages/🦀️rust`), nearest first, at most `count` (default: the declared number). */
export function limitsCratesOfV1(root:string,path:string,ports:LimitsCratePortsV1={},limits:typeof policy=policy,count:number=limits.crate.maximumCrates):readonly LimitsCrateV1[]{
 const found:LimitsCrateV1[]=[],seen=new Set<string>();
 for(let directory=posix(path);found.length<count;directory=directory.includes("/")?directory.slice(0,directory.lastIndexOf("/")):""){
  for(const folder of limits.crate.manifestFolders){
   const manifest=[directory,...folder,"Cargo.toml"].filter(part=>part!=="").join("/");
   if(seen.has(manifest)||!existsSync(join(root,manifest)))continue;
   seen.add(manifest);
   const crate=limitsReadCrateV1(root,manifest,ports);
   if(crate!==undefined)found.push(crate);
  }
  if(directory==="")break;
 }
 return found;
}

/** 🧭️ The cfg sets a crate is measured under: the running platform, wasm32 (the WASI component) and browser (wasm32-unknown-unknown, where `not(target_env = "p2")` code is compiled). The values are the ones `rustc --print cfg` reports for the matching targets, values unquoted as the compiler admission writes them; a set carries the default features of the crate. */
export function limitsCfgSetsV1(features:readonly string[],platform:string=process.platform,architecture:string=process.arch):readonly Readonly<{name:string;cfg:readonly string[]}>[]{
 const set=rules.cfg,platforms=set.platforms as Readonly<Record<string,readonly string[]>>,architectures=set.architectures as Readonly<Record<string,readonly string[]>>,feature=features.map(name=>`feature=${name}`);
 return [
  {name:"host",cfg:[...set.common,...platforms[platform]??[],...architectures[architecture]??[],...feature]},
  {name:"wasm32",cfg:[...set.wasm,...feature]},
  {name:"browser",cfg:[...set.browser,...feature]},
 ];
}

/** 🔢️ The largest closure of a crate: every entry (test, example and bench targets and the library test harness with cfg `test`, the others under host, wasm32 and browser)  read by the compiler admission's own source closure (`readRustSourceClosureV1`, the counter of the gate, `activeLines` per file summed), the maximum kept. Read-only limits leave compiler-generated references pending for compiler dep-info qualification. Undefined when the crate has no readable entry. */
export async function limitsMeasureCrateV1(root:string,crate:LimitsCrateV1,ports:LimitsCratePortsV1={}):Promise<LimitsClosureV1|undefined>{
 const read=async(path:string)=>{
  ports.signal?.throwIfAborted();
  return ports.read?ports.read(path):readLimitsFileV1(root,posix(relative(root,path)),policy.limits.maximumFileBytes);
 },manifestDirectory=resolve(root,dirname(crate.manifest));
 const compilerGenerated=ports.deferCompilerGenerated===false?undefined:()=>undefined;
 let best:Omit<LimitsClosureV1,"members"|"physical"|"embedded"|"source">|undefined;const members=new Set<string>(),embedded={files:0,bytes:0};
 const empty={value:0,entry:"",set:""},physical:Record<"files"|"bytes",LimitsPhysicalPeakV1>={files:empty,bytes:empty};
 const sets=limitsCfgSetsV1(crate.features,ports.platform,ports.architecture);
 const source:Partial<Record<LimitsSourceAxisV1,LimitsSourcePeakV1>>={};
 const manifest=posix(relative(root,resolve(root,crate.manifest)));
 for(const entry of crate.entries.filter(entry=>ports.kinds?.includes(entry.kind)??true).slice(0,rules.maximumEntries))for(const set of entry.kind==="lib"||entry.kind==="bin"||entry.kind==="build"?sets:sets.slice(0,1).map(set=>({name:set.name,cfg:[...set.cfg,"test"]}))){
  ports.signal?.throwIfAborted();
  let inputs;try{inputs=await readRustSourceClosureV1([entry.path],resolve(root),set.cfg,read,{manifestDirectory,generated:()=>undefined,compilerGenerated});}catch{ports.signal?.throwIfAborted();continue;}
  const {embedded:data,...counts}=rustSourceCountsV1(inputs);
  const {lines}=counts,unit=posix(relative(root,entry.path))+(entry.kind==="lib-test"?" (test)":"");
  let sortedLines:LimitsClosureV1['files']|undefined;
  const sourceFiles=()=>sortedLines??=inputs.map(input=>({path:input.path,lines:input.activeLines})).sort((a,b)=>b.lines-a.lines||(a.path<b.path?-1:a.path>b.path?1:0));
  const largestBytes=()=>inputs.filter(input=>input.kind==="source").map(input=>({path:input.path,bytes:input.bytes}))
    .sort((a,b)=>b.bytes-a.bytes||(a.path<b.path?-1:a.path>b.path?1:0)).slice(0,rules.largestFiles).map(file=>`${file.path} (${file.bytes})`).join(", ");
  embedded.files=Math.max(embedded.files,data.files);embedded.bytes=Math.max(embedded.bytes,data.bytes);
  for(const axis of ["files","bytes"] as const){
   const value=counts[axis];
   if(value>physical[axis].value)physical[axis]={value,entry:unit,set:set.name};
  }
  for(const input of inputs)members.add(input.path);
  if(best===undefined||lines>best.lines)best={lines,entry:unit,set:set.name,files:sourceFiles()};
  if(ports.deferCompilerGenerated===false)continue;
  const boundary=effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary as CargoSourceBoundaryPolicyV1,crate.ownBoundary,{manifest,packageName:crate.name,target:entry.target,kind:entry.unitKind});
  const ceilings={lines:boundary.maxActiveLines,files:boundary.maxSourceFiles,bytes:boundary.maxSourceBytes};
  for(const axis of sourceAxes){
   const value=counts[axis],limit=ceilings[axis],previous=source[axis];
   if(previous&&BigInt(value)*BigInt(previous.limit)<=BigInt(previous.value)*BigInt(limit))continue;
   const detail=axis==="lines"?{files:inputs.length,largest:sourceFiles().slice(0,rules.largestFiles).map(file=>`${file.path} (${file.lines})`).join(", ")}:
    axis==="bytes"?{largest:largestBytes()}:{};
   source[axis]={value,limit,entry:unit,set:set.name,...detail};
  }
 }
 return best===undefined?undefined:{...best,members,physical,embedded,source};
}

/** 🚦️ Compares the largest measured count on every axis with the package boundary. */
export const limitsExcessV1=(crate:LimitsCrateV1,closure:LimitsClosureV1):readonly ("files"|"bytes"|"lines")[]=>cargoSourceBoundaryExcessV1(crate.boundary,{files:closure.physical.files.value,bytes:closure.physical.bytes.value,lines:closure.lines});

export const limitsOverV1=limitsExcessV1;

/** 🧱️ The refusal the compiler admission would raise for one measured crate, in the admission's own keys so the early check and the install flight say the same thing: files, bytes or active lines over the configured boundary. Undefined when the crate fits. */
export function limitsRefusalV1(crate:LimitsCrateV1,closure:LimitsClosureV1):Error|undefined{
 const excess=limitsExcessV1(crate,closure),{files,bytes}=closure.physical;
 if(excess.includes("files")||excess.includes("bytes"))return refuseProcessV1("breach","source.boundary-exceeded",{crate:crate.name,files:files.value,maxFiles:crate.boundary.maxSourceFiles,bytes:bytes.value,maxBytes:crate.boundary.maxSourceBytes});
 if(excess.includes("lines"))return refuseProcessV1("breach","source.active-lines-exceeded",{crate:crate.name,lines:closure.lines,maxLines:crate.boundary.maxActiveLines});
 return undefined;
}

/** 📣️ The line the native `repo cargo` verb prints for a crate over its boundary, English and German one after the other, `reported` under the report enforcement and `refused` under refuse: the one text of both twins. */
export function limitsBoundaryLineV1(crate:LimitsCrateV1,closure:LimitsClosureV1,verb:string,kinds:readonly string[],key:"boundary.reported"|"boundary.refused"="boundary.reported"):string{
 const values={crate:crate.name,verb,over:limitsOverV1(crate,closure).join(", "),kinds:kinds.join(", "),files:closure.physical.files.value,maxFiles:crate.boundary.maxSourceFiles,bytes:closure.physical.bytes.value,maxBytes:crate.boundary.maxSourceBytes,lines:closure.lines,maxLines:crate.boundary.maxActiveLines,
  embeddedFiles:closure.embedded.files,embeddedBytes:closure.embedded.bytes};
 return `${limitsTextV1("en",key,values)} / ${limitsTextV1("de",key,values)}`;
}

/** 🚦️ Measures every crate through the admission's own closure counter and throws the first refusal the install flight would raise, after warning (through `warn`) for every count above the admission's warning share; the fast early form of the compiler admission, run before the compiler is dispatched. With `report` the crates over their boundary are described through it instead of refused, and the command goes on. */
export async function limitsAdmitCratesV1(root:string,crates:readonly LimitsCrateV1[],ports:LimitsCratePortsV1&Readonly<{warn?:(line:string)=>void;report?:(line:string)=>void;verb?:string}>={}):Promise<void>{
 for(const crate of crates){
  ports.signal?.throwIfAborted();
  const closure=await limitsMeasureCrateV1(root,crate,{...ports,deferCompilerGenerated:false});
  if(closure===undefined)continue;
  const refusal=limitsRefusalV1(crate,closure);
  if(refusal!==undefined){
   if(ports.report===undefined)throw refusal;
   ports.report(limitsBoundaryLineV1(crate,closure,ports.verb??"",ports.kinds??[]));
   continue;
  }
  for(const row of cargoSourceBoundaryPressureV1(crate.boundary,{files:closure.physical.files.value,bytes:closure.physical.bytes.value,lines:closure.lines}))ports.warn?.(cargoSourceBoundaryWarningV1(crate.name,row));
 }
}
