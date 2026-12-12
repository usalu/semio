import {existsSync,readdirSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {refuseProcessV1} from "../../../../../../../🔨️modules/🏃️process/📖️texts/🟦️.ts";
import {readLimitsFileV1} from "../📁️inventory/🟦️.ts";
import {limitsTextV1} from "../📖️texts/🟦️.ts";
import caching from "../../../⚡️caching/🔣️policy.json" with {type:"json"};
import {readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {cargoSourceBoundaryExcessV1,cargoSourceBoundaryPressureV1,cargoSourceBoundaryWarningV1,effectiveCargoSourceBoundaryV1,type CargoSourceBoundaryPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";

/** 🧱️ One compilation entry of a crate with the absolute path of its root file: its library, a binary, its build script, the library built as its own test harness (`lib-test`, cfg `test`), an integration test, an example or a bench (all compiled with cfg `test` or as binaries of the host). */
export type LimitsEntryV1=Readonly<{kind:"lib"|"bin"|"build"|"lib-test"|"test"|"example"|"bench";path:string}>;
/** 🦀️ A crate as the compiler admission sees it: the package, its entries, the boundary that applies (the repository boundary tightened by the crate's own `rust-source-boundary`), the default features and the declared dependencies. */
export type LimitsCrateV1=Readonly<{name:string;manifest:string;entries:readonly LimitsEntryV1[];boundary:CargoSourceBoundaryPolicyV1;features:readonly string[];dependencies:number}>;
/** 📏️ The largest closure of a crate: its active lines, the entry and cfg set that reach them, the source files with theirs (largest first) and every file any entry reads under any set. */
type LimitsPhysicalPeakV1=Readonly<{value:number;entry:string;set:string;largest?:string}>;
export type LimitsClosureV1=Readonly<{lines:number;entry:string;set:string;files:readonly Readonly<{path:string;lines:number}>[];members:ReadonlySet<string>;physical:Readonly<Record<"files"|"bytes",LimitsPhysicalPeakV1>>;embedded:Readonly<{files:number;bytes:number}>}>;
/** 🔌️ The seams of the crate measurement; tests replace them. */
export type LimitsCratePortsV1=Readonly<{toml?:(text:string)=>unknown;read?:(path:string)=>Promise<Uint8Array|null>;platform?:string;architecture?:string;signal?:AbortSignal;kinds?:readonly LimitsEntryV1["kind"][]}>;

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
 const directory=dirname(manifest),at=(path:string):string=>resolve(root,directory,path),entries:LimitsEntryV1[]=[],add=(kind:LimitsEntryV1["kind"],path:string):void=>{if(existsSync(path)&&!entries.some(entry=>entry.path===path))entries.push({kind,path});};
 const lib=table(parsed.lib);
 add("lib",at(typeof lib.path==="string"?lib.path:rules.libraryPath));
 for(const bin of Array.isArray(parsed.bin)?parsed.bin as unknown[]:[]){const one=table(bin);if(typeof one.path==="string")add("bin",at(one.path));}
 add("bin",at(rules.binaryPath));
 add("build",at(typeof pkg.build==="string"?pkg.build:rules.buildPath));
 const library=entries.find(entry=>entry.kind==="lib");
 if(library!==undefined)entries.push({kind:"lib-test",path:library.path});
 for(const kind of ["test","example","bench"] as const){
  for(const target of Array.isArray(parsed[kind])?parsed[kind] as unknown[]:[]){const one=table(target);if(typeof one.path==="string")add(kind,at(one.path));}
  const folder=at(rules.targetFolders[kind]);
  let names:import("node:fs").Dirent[]=[];try{names=readdirSync(folder,{withFileTypes:true});}catch{}
  for(const entry of names.sort((a,b)=>a.name<b.name?-1:1)){
   if(entry.isFile()&&entry.name.endsWith(".rs"))add(kind,join(folder,entry.name));
   else if(entry.isDirectory())add(kind,join(folder,entry.name,"main.rs"));
  }
 }
 const semio=table(table(pkg.metadata).semio);
 return {name,manifest,entries,boundary:limitsBoundaryV1(semio["rust-source-boundary"]),features:limitsDefaultFeaturesV1(table(parsed.features)),dependencies:Object.keys(table(parsed.dependencies)).length+Object.keys(table(parsed["build-dependencies"])).length};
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

/** 🧭️ The cfg sets a crate is measured under: the running platform and wasm32. The values are the ones `rustc --print cfg` reports for the matching targets, values unquoted as the compiler admission writes them; a set carries the default features of the crate. */
export function limitsCfgSetsV1(features:readonly string[],platform:string=process.platform,architecture:string=process.arch):readonly Readonly<{name:string;cfg:readonly string[]}>[]{
 const set=rules.cfg,platforms=set.platforms as Readonly<Record<string,readonly string[]>>,architectures=set.architectures as Readonly<Record<string,readonly string[]>>,feature=features.map(name=>`feature=${name}`);
 return [
  {name:"host",cfg:[...set.common,...platforms[platform]??[],...architectures[architecture]??[],...feature]},
  {name:"wasm32",cfg:[...set.wasm,...feature]},
 ];
}

/** 🔢️ The largest closure of a crate: every entry (test, example and bench targets and the library test harness with cfg `test`, the others under host and wasm32)  read by the compiler admission's own source closure (`readRustSourceClosureV1`, the counter of the gate, `activeLines` per file summed), the maximum kept. Undefined when the crate has no entry or none of its entries can be read (the gate names such a crate itself). */
export async function limitsMeasureCrateV1(root:string,crate:LimitsCrateV1,ports:LimitsCratePortsV1={}):Promise<LimitsClosureV1|undefined>{
 const read=async(path:string)=>{
  ports.signal?.throwIfAborted();
  return ports.read?ports.read(path):readLimitsFileV1(root,posix(relative(root,path)),policy.limits.maximumFileBytes);
 },manifestDirectory=resolve(root,dirname(crate.manifest));
 let best:Omit<LimitsClosureV1,"members"|"physical"|"embedded">|undefined;const members=new Set<string>(),embedded={files:0,bytes:0};
 const empty={value:0,entry:"",set:""},physical:Record<"files"|"bytes",LimitsPhysicalPeakV1>={files:empty,bytes:empty};
 const sets=limitsCfgSetsV1(crate.features,ports.platform,ports.architecture);
 for(const entry of crate.entries.filter(entry=>ports.kinds?.includes(entry.kind)??true).slice(0,rules.maximumEntries))for(const set of entry.kind==="lib"||entry.kind==="bin"||entry.kind==="build"?sets:sets.slice(0,1).map(set=>({name:set.name,cfg:[...set.cfg,"test"]}))){
  ports.signal?.throwIfAborted();
  let inputs;try{inputs=await readRustSourceClosureV1([entry.path],resolve(root),set.cfg,read,{manifestDirectory,generated:()=>undefined});}catch{ports.signal?.throwIfAborted();continue;}
  const {lines,embedded:data,...counts}=rustSourceCountsV1(inputs);
  embedded.files=Math.max(embedded.files,data.files);embedded.bytes=Math.max(embedded.bytes,data.bytes);
  const unit=posix(relative(root,entry.path))+(entry.kind==="lib-test"?" (test)":"");
  for(const axis of ["files","bytes"] as const){
   const value=counts[axis];
   if(value<=physical[axis].value)continue;
   const largest=axis==="bytes"?inputs.filter(input=>input.kind!=="embedded").map(input=>({path:posix(relative(root,resolve(root,input.path))),bytes:input.bytes}))
    .sort((a,b)=>b.bytes-a.bytes||(a.path<b.path?-1:1)).slice(0,rules.largestFiles).map(file=>`${file.path} (${file.bytes})`).join(", "):undefined;
   physical[axis]={value,entry:unit,set:set.name,...largest===undefined?{}:{largest}};
  }
  for(const input of inputs)members.add(posix(relative(root,resolve(root,input.path))));
  if(best===undefined||lines>best.lines)best={lines,entry:unit,set:set.name,files:inputs.map(input=>({path:posix(relative(root,resolve(root,input.path))),lines:input.activeLines})).sort((a,b)=>b.lines-a.lines||(a.path<b.path?-1:1))};
 }
 return best===undefined?undefined:{...best,members,physical,embedded};
}

/** 🚦️ Compares the largest measured count on every axis with the package boundary. */
export const limitsExcessV1=(crate:LimitsCrateV1,closure:LimitsClosureV1):readonly ("files"|"bytes"|"lines")[]=>cargoSourceBoundaryExcessV1(crate.boundary,{files:closure.physical.files.value,bytes:closure.physical.bytes.value,lines:closure.lines});

/** 🧮️ Every axis on which a measured crate is over: authored files, bytes or active lines over its boundary, embedded data over the closure ceiling. */
export const limitsOverV1=(crate:LimitsCrateV1,closure:LimitsClosureV1):readonly ("files"|"bytes"|"lines"|"embedded")[]=>[...limitsExcessV1(crate,closure),...closure.embedded.files>rustEmbeddedCeilingV1.files||closure.embedded.bytes>rustEmbeddedCeilingV1.bytes?["embedded" as const]:[]];

/** 🧱️ The refusal the compiler admission would raise for one measured crate, in the admission's own keys so the early check and the install flight say the same thing: authored files or bytes over the boundary, active lines over it, or embedded data over the closure ceiling. Undefined when the crate fits. */
export function limitsRefusalV1(crate:LimitsCrateV1,closure:LimitsClosureV1):Error|undefined{
 const excess=limitsExcessV1(crate,closure),{files,bytes}=closure.physical;
 if(excess.includes("files")||excess.includes("bytes"))return refuseProcessV1("breach","source.boundary-exceeded",{crate:crate.name,files:files.value,maxFiles:crate.boundary.maxSourceFiles,bytes:bytes.value,maxBytes:crate.boundary.maxSourceBytes});
 if(excess.includes("lines"))return refuseProcessV1("breach","source.active-lines-exceeded",{crate:crate.name,lines:closure.lines,maxLines:crate.boundary.maxActiveLines});
 if(closure.embedded.files>rustEmbeddedCeilingV1.files||closure.embedded.bytes>rustEmbeddedCeilingV1.bytes)return refuseProcessV1("breach","source.embedded-exceeded",{crate:crate.name,files:closure.embedded.files,maxFiles:rustEmbeddedCeilingV1.files,bytes:closure.embedded.bytes,maxBytes:rustEmbeddedCeilingV1.bytes});
 return undefined;
}

/** 📣️ The line the native `repo cargo` verb prints for a crate over its boundary, English and German one after the other, `reported` under the report enforcement and `refused` under refuse: the one text of both twins. */
export function limitsBoundaryLineV1(crate:LimitsCrateV1,closure:LimitsClosureV1,verb:string,kinds:readonly string[],key:"boundary.reported"|"boundary.refused"="boundary.reported"):string{
 const values={crate:crate.name,verb,over:limitsOverV1(crate,closure).join(", "),kinds:kinds.join(", "),files:closure.physical.files.value,maxFiles:crate.boundary.maxSourceFiles,bytes:closure.physical.bytes.value,maxBytes:crate.boundary.maxSourceBytes,lines:closure.lines,maxLines:crate.boundary.maxActiveLines,
  embeddedFiles:closure.embedded.files,maxEmbeddedFiles:rustEmbeddedCeilingV1.files,embeddedBytes:closure.embedded.bytes,maxEmbeddedBytes:rustEmbeddedCeilingV1.bytes};
 return `${limitsTextV1("en",key,values)} / ${limitsTextV1("de",key,values)}`;
}

/** 🚦️ Measures every crate through the admission's own closure counter and throws the first refusal the install flight would raise, after warning (through `warn`) for every count above the admission's warning share; the fast early form of the compiler admission, run before the compiler is dispatched. With `report` the crates over their boundary are described through it instead of refused, and the command goes on. */
export async function limitsAdmitCratesV1(root:string,crates:readonly LimitsCrateV1[],ports:LimitsCratePortsV1&Readonly<{warn?:(line:string)=>void;report?:(line:string)=>void;verb?:string}>={}):Promise<void>{
 for(const crate of crates){
  ports.signal?.throwIfAborted();
  const closure=await limitsMeasureCrateV1(root,crate,ports);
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
