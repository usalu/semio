import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,readFileSync,readdirSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,posix,relative,resolve,sep} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {LAND_SCRIPT_EXTENSIONS_V1,landResolveSpecifierV1,landSpecifierPathV1} from "../../🚉️land/🧭️resolver/🟦️.ts";
import {landSpecifiersV1} from "../../🚉️land/🔭️scan/🟦️.ts";
import {moduleCandidatesV1,moduleDeclarationsV1,rustStringV1,type ModuleMountV1} from "../🧭️module-paths/🟦️.ts";
import {rustTokensV1} from "../🧾️rust-source/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

export type MissingTargetKindV1="import"|"module"|"include"|"manifest";
/** 🔗️ One place where a source names a file: the importer, the path it means and the files that would satisfy it (checkout-relative). */
export type TargetReferenceV1=Readonly<{kind:MissingTargetKindV1;importer:string;target:string;candidates:readonly string[];specifier?:string}>;
export type MissingTargetHolderV1=Readonly<{origin:string;operation:"put"|"delete";atMs:number}>;
export type MissingTargetV1=Readonly<{kind:MissingTargetKindV1;target:string;candidates:readonly string[];importers:readonly string[];importerCount:number;holder?:MissingTargetHolderV1}>;
export type MissingTargetsReportV1=Readonly<{version:1;origin:string;atMs:number;milliseconds:number;files:number;total:number;findings:readonly MissingTargetV1[]}>;
/** 🧾️ What `repo fleet status` reads of the newest report: how old it is, how many targets are missing and the first rows. */
export type MissingTargetsFactV1=Readonly<{origin:string;ageSeconds:number;total:number;rows:readonly Readonly<{kind:MissingTargetKindV1;target:string;importer:string;others:number;holder?:string;operation?:"put"|"delete"}>[]}>;
export type MissingTargetsPolicyV1=Readonly<typeof policy>;

const compare=(a:string,b:string):number=>a<b?-1:a>b?1:0;
const slash=(path:string):string=>sep==="/"?path:path.split(sep).join("/");
const RELATIVE=/["'`]\.\.?\//u,RUST=/\bmod\s+\w+\s*;|#\s*\[\s*path\b|\binclude(?:_str|_bytes)?\s*!/u;

/** 🗣️ One line of the scan in one language. */
export const missingTargetsTextV1=(language:"en"|"de",key:keyof typeof texts,values:Readonly<Record<string,string|number>>={}):string=>texts[key][language].replace(/\{(\w+)\}/gu,(whole,name:string)=>String(values[name]??whole));

/** 📜️ The relative imports of a script, as the dangling-imports gate of `repo land` reads them. */
function scriptReferencesV1(root:string,importer:string,text:string):TargetReferenceV1[]{
 if(!RELATIVE.test(text)||/\.d\.[cm]?ts$/u.test(importer))return [];
 const directory=join(root,dirname(importer)),found:TargetReferenceV1[]=[];
 for(const specifier of new Set(landSpecifiersV1(text))){
  if(landResolveSpecifierV1(directory,specifier)!==undefined)continue;
  const target=slash(relative(root,landSpecifierPathV1(directory,specifier)));
  if(target===".."||target.startsWith("../"))continue;
  found.push({kind:"import",importer,target,candidates:[target,...LAND_SCRIPT_EXTENSIONS_V1.map(extension=>target+extension)],specifier});
 }
 return found;
}

/** 🕸️ What the Rust sources and manifests read so far say about crates: who loads which file, which file starts a crate of which manifest folder, and the includes below `CARGO_MANIFEST_DIR` that can only be judged once all of that is known. */
export type CrateGraphV1=Readonly<{loaders:Map<string,string[]>;roots:Map<string,string[]>;deferred:{importer:string;path:string}[]}>;
export const crateGraphV1=():CrateGraphV1=>({loaders:new Map(),roots:new Map(),deferred:[]});
const link=(into:Map<string,string[]>,key:string,value:string):void=>{(into.get(key)??into.set(key,[]).get(key)!).push(value);};

/** 🏠️ The `CARGO_MANIFEST_DIR` folders of a source: those of every crate whose root loads it, directly or through other files. */
const manifestFoldersV1=(graph:CrateGraphV1,file:string):readonly string[]=>{
 const seen=new Set([file]),found=new Set<string>();
 for(const one of seen){
  for(const folder of graph.roots.get(one)??[])found.add(folder);
  for(const loader of graph.loaders.get(one)??[])seen.add(loader);
 }
 return [...found].sort(compare);
};

/** ⚓️ The includes below `CARGO_MANIFEST_DIR` whose file exists for no crate that loads their source; a source no crate is known to load stays unjudged. */
function manifestIncludesV1(root:string,graph:CrateGraphV1):TargetReferenceV1[]{
 return graph.deferred.flatMap(({importer,path})=>{
  const candidates=manifestFoldersV1(graph,importer).map(folder=>posix.join(folder,path)).filter(target=>target!==".."&&!target.startsWith("../"));
  return candidates.length===0||candidates.some(one=>existsSync(join(root,one)))?[]:[{kind:"include" as const,importer,target:candidates[0]!,candidates}];
 });
}

/** 🦀️ The files a Rust source loads by name: `mod` declarations with or without `#[path]`, and `include!`, `include_str!` and `include_bytes!` of a literal path (also below `CARGO_MANIFEST_DIR`). */
function rustReferencesV1(root:string,importer:string,text:string,graph:CrateGraphV1):TargetReferenceV1[]{
 if(!RUST.test(text))return [];
 const found:TargetReferenceV1[]=[],directory=posix.dirname(importer),stem=posix.basename(importer,".rs");
 const add=(kind:MissingTargetKindV1,candidates:readonly string[])=>{
  const present=candidates.filter(one=>statSync(join(root,one),{throwIfNoEntry:false})?.isFile()===true);
  for(const one of present)if(one.endsWith(".rs"))link(graph.loaders,one,importer);
  if(present.length>0)return;
  found.push({kind,importer,target:candidates[0]!,candidates});
 };
 for(const declaration of moduleDeclarationsV1(text)){
  if(declaration.path!==undefined){
   const candidates=moduleCandidatesV1(importer,declaration as ModuleMountV1);
   if(candidates!==undefined)add("module",candidates);
   continue;
  }
  const bases=[posix.join(directory,...declaration.inline),posix.join(directory,stem,...declaration.inline)];
  add("module",bases.flatMap(base=>[posix.join(base,declaration.module+".rs"),posix.join(base,declaration.module,"mod.rs")]));
 }
 const tokens=rustTokensV1(text),at=(index:number):string=>tokens[index]?.text??"";
 for(let index=0;index<tokens.length;index++){
  if(tokens[index]!.kind!=="id"||!/^include(?:_str|_bytes)?$/u.test(at(index))||at(index+1)!=="!"||!"([{".includes(at(index+2)))continue;
  if(tokens[index+3]?.kind==="str"){
   const path=rustStringV1(tokens[index+3]!);
   if(path===undefined||/^[\\/]|[\\:\0$]/u.test(path))continue;
   const target=posix.join(directory,path);
   if(target!==".."&&!target.startsWith("../"))add("include",[target]);
  }else if(at(index+3)==="concat"&&at(index+6)==="env"&&at(index+7)==="!"&&at(index+9)==='"CARGO_MANIFEST_DIR"'){
   const parts:string[]=[];
   let next=index+11;
   while(at(next)===","&&tokens[next+1]?.kind==="str"){parts.push(rustStringV1(tokens[next+1]!)??"");next+=2;}
   if(at(next)===")"&&parts.length>0)graph.deferred.push({importer,path:"."+parts.join("")});
  }
 }
 return found;
}

/** 📦️ The files a Cargo manifest names: target paths, the build script, path dependencies, patches and literal workspace members. */
function manifestReferencesV1(root:string,importer:string,text:string,graph:CrateGraphV1):TargetReferenceV1[]{
 let manifest:Record<string,any>;
 try{manifest=Bun.TOML.parse(text) as Record<string,any>;}catch{return [];}
 const directory=posix.dirname(importer),files:string[]=[],folders:string[]=[];
 const path=(row:any,into:string[])=>{if(typeof row?.path==="string")into.push(row.path);};
 if(typeof manifest.package?.build==="string")files.push(manifest.package.build);
 path(manifest.lib,files);
 for(const key of ["bin","test","bench","example"])for(const row of [manifest[key]??[]].flat())path(row,files);
 const owners=[manifest,manifest.workspace,...Object.values(manifest.target??{})] as any[];
 const tables=[...owners.flatMap(owner=>[owner?.dependencies,owner?.["dev-dependencies"],owner?.["build-dependencies"]]),...Object.values(manifest.patch??{}),manifest.replace] as any[];
 for(const table of tables)for(const row of Object.values(table??{}))path(row,folders);
 for(const member of (manifest.workspace?.members??[]) as string[])if(!/[*?[]/u.test(member))folders.push(member);
 if(manifest.package!==undefined)for(const source of [...files,"src/lib.rs","src/main.rs","build.rs"])link(graph.roots,posix.join(directory,source),directory);
 return [...files,...folders.map(folder=>posix.join(folder,"Cargo.toml"))].flatMap(named=>{
  if(posix.isAbsolute(named))return [];
  const target=posix.join(directory,named);
  return target===".."||target.startsWith("../")||existsSync(join(root,target))?[]:[{kind:"manifest" as const,importer,target,candidates:[target]}];
 });
}

/** 🔎️ Every reference of one file that no file satisfies, an empty list for a file the scan does not read; what the file says about crates goes into the graph. */
export function missingReferencesV1(root:string,importer:string,text:string,graph:CrateGraphV1):readonly TargetReferenceV1[]{
 if(LAND_SCRIPT_EXTENSIONS_V1.some(extension=>importer.endsWith(extension)))return scriptReferencesV1(root,importer,text);
 if(importer.endsWith(".rs"))return rustReferencesV1(root,importer,text,graph);
 return posix.basename(importer)==="Cargo.toml"?manifestReferencesV1(root,importer,text,graph):[];
}

/** 🙈️ The paths among the given ones that the ignore rules of the checkout exclude: outputs every machine builds for itself, which no change can bring. */
export function gitIgnoredV1(root:string,paths:readonly string[]):ReadonlySet<string>{
 if(paths.length===0)return new Set();
 const run=spawnSync("git",["-c","core.quotePath=false","check-ignore","--no-index","-z","--stdin"],{cwd:root,input:paths.join("\0")+"\0",encoding:"utf8",maxBuffer:64*1024*1024});
 if(run.status!==0&&run.status!==1)throw Error(`git check-ignore: ${run.error?.message??run.stderr}`);
 return new Set(run.stdout.split("\0").filter(Boolean));
}

/** 🚶️ The files the scan reads, checkout-relative: scripts, Rust sources and Cargo manifests below the roots and at the top. Links and skipped folders are not followed. */
export function scannedFilesV1(root:string,limits:MissingTargetsPolicyV1=policy):readonly string[]{
 const found:string[]=[],skipped=new Set(limits.skippedFolders),importers=new Set(limits.skippedImporterFolders);
 const read=(name:string):boolean=>name.endsWith(".rs")||name==="Cargo.toml"||LAND_SCRIPT_EXTENSIONS_V1.some(extension=>name.endsWith(extension));
 const walk=(folder:string,deep:boolean)=>{
  let rows;
  try{rows=readdirSync(join(root,folder),{withFileTypes:true});}catch{return;}
  for(const row of rows){
   const path=folder===""?row.name:folder+"/"+row.name;
   if(row.isDirectory()){if(deep&&!skipped.has(row.name)&&!importers.has(row.name))walk(path,true);}
   else if(row.isFile()&&read(row.name))found.push(path);
  }
 };
 walk("",false);
 for(const top of limits.roots)walk(top,true);
 return found.sort(compare);
}

export type ScanOptionsV1=Readonly<{signal?:AbortSignal;progress?:(done:number,total:number)=>void;ignored?:(root:string,paths:readonly string[])=>ReadonlySet<string>;limits?:MissingTargetsPolicyV1}>;

/** 🕳️ Reads the whole tree and names every target that is not there, with the sources that need it; it places and deletes nothing. It yields to the event loop, reports progress and stops on the signal. References of ignored sources or to ignored targets are dropped. */
export async function missingTargetsScanV1(root:string,options:ScanOptionsV1={}):Promise<Readonly<{files:number;findings:readonly MissingTargetV1[]}>>{
 const limits=options.limits??policy,files=scannedFilesV1(root,limits),references:TargetReferenceV1[]=[],graph=crateGraphV1();
 for(let index=0;index<files.length;index++){
  if(index%limits.limits.yieldFiles===0){await new Promise(done=>setImmediate(done));options.signal?.throwIfAborted();}
  if(index%limits.limits.progressFiles===0)options.progress?.(index,files.length);
  let text:string;
  try{
   if(statSync(join(root,files[index]!)).size>limits.limits.maximumFileBytes)continue;
   text=readFileSync(join(root,files[index]!),"utf8");
  }catch{continue;}
  for(const reference of missingReferencesV1(root,files[index]!,text,graph))references.push(reference);
 }
 references.push(...manifestIncludesV1(root,graph));
 options.progress?.(files.length,files.length);
 const ignored=(options.ignored??gitIgnoredV1)(root,[...new Set(references.flatMap(one=>[one.importer,one.target]))]);
 const byTarget=new Map<string,{reference:TargetReferenceV1;importers:Set<string>}>();
 for(const reference of references){
  if(ignored.has(reference.importer)||ignored.has(reference.target))continue;
  const key=reference.kind+"\0"+reference.target,row=byTarget.get(key)??{reference,importers:new Set<string>()};
  row.importers.add(reference.importer);byTarget.set(key,row);
 }
 const test=(path:string):number=>/🧪️tests|\.test\.[a-z]+$/u.test(path)?1:0;
 const findings=[...byTarget.values()].map(({reference,importers})=>{
  const ordered=[...importers].sort((a,b)=>test(a)-test(b)||compare(a,b));
  return {kind:reference.kind,target:reference.target,candidates:reference.candidates,importers:ordered.slice(0,limits.limits.maximumImporters),importerCount:ordered.length};
 }).sort((a,b)=>test(a.importers[0]!)-test(b.importers[0]!)||compare(a.target,b.target)||compare(a.kind,b.kind));
 return {files:files.length,findings};
}

const PATH_FIELD=/"path":"((?:[^"\\]|\\.)*)"/u;

/** 📒️ Adds to each finding the last thing the journals of the fleet store say about one of its candidate files: who put or deleted it, and when. A finding no journal of the lookback names stays without. */
export async function missingTargetHoldersV1(store:string,findings:readonly MissingTargetV1[],nowMs:number,signal?:AbortSignal,limits:MissingTargetsPolicyV1=policy):Promise<readonly MissingTargetV1[]>{
 const wanted=new Map<string,number[]>(),latest=new Map<number,{clock:string;holder:MissingTargetHolderV1}>();
 findings.forEach((finding,index)=>{for(const path of finding.candidates)(wanted.get(path)??wanted.set(path,[]).get(path)!).push(index);});
 if(wanted.size===0)return findings;
 const origins=join(store,...limits.store.directory),since=nowMs-limits.limits.journalLookbackDays*86_400_000;
 const list=(folder:string):readonly string[]=>{try{return readdirSync(folder).sort();}catch{return [];}};
 for(const origin of list(origins))for(const name of list(join(origins,origin,limits.store.segments))){
  if(!name.endsWith(".jsonl"))continue;
  await new Promise(done=>setImmediate(done));signal?.throwIfAborted();
  const file=join(origins,origin,limits.store.segments,name);
  let text:string;
  try{if(statSync(file).mtimeMs<since)continue;text=readFileSync(file,"utf8");}catch{continue;}
  for(const line of text.split("\n")){
   const field=PATH_FIELD.exec(line)?.[1];
   if(field===undefined)continue;
   const indices=wanted.get(field.includes("\\")?JSON.parse(`"${field}"`) as string:field);
   if(indices===undefined)continue;
   let event:{operation?:string;hlc?:string};
   try{event=JSON.parse(line);}catch{continue;}
   if(event.operation!=="put"&&event.operation!=="delete"||typeof event.hlc!=="string")continue;
   const atMs=Number(event.hlc.split("-")[0]);
   for(const index of indices){const known=latest.get(index);if(known===undefined||known.clock<event.hlc)latest.set(index,{clock:event.hlc,holder:{origin,operation:event.operation,atMs}});}
  }
 }
 return findings.map((finding,index)=>latest.has(index)?{...finding,holder:latest.get(index)!.holder}:finding);
}

/** 📝️ Publishes the report of this machine to the fleet store, replacing the earlier one atomically. */
export function writeMissingTargetsReportV1(store:string,report:MissingTargetsReportV1,limits:MissingTargetsPolicyV1=policy):string{
 const file=join(store,...limits.store.directory,report.origin,limits.store.recordFile),kept={...report,findings:report.findings.slice(0,limits.limits.maximumFindings)};
 mkdirSync(dirname(file),{recursive:true});
 writeFileSync(file+".tmp",JSON.stringify(kept));
 renameSync(file+".tmp",file);
 return file;
}

/** ✅️ The errors of a report against its schema; the empty list means valid. */
export const validateMissingTargetsReportV1=(value:unknown):readonly unknown[]=>validateJsonSchemaSubset({$ref:"#/definitions/Report"},value,schema as never);

/** 📥️ A report read from the fleet store, `undefined` when it is absent, oversized or invalid. */
export function readMissingTargetsReportV1(file:string,limits:MissingTargetsPolicyV1=policy):MissingTargetsReportV1|undefined{
 try{
  if(statSync(file).size>limits.limits.maximumRecordBytes)return undefined;
  const value=JSON.parse(readFileSync(file,"utf8")) as unknown;
  return validateMissingTargetsReportV1(value).length===0?value as MissingTargetsReportV1:undefined;
 }catch{return undefined;}
}

/** 🧾️ The newest report of the fleet store as `repo fleet status` shows it, the targets a journal names first; `undefined` when no machine published one. */
export function readMissingTargetsFactV1(store:string,nowMs:number,limits:MissingTargetsPolicyV1=policy):MissingTargetsFactV1|undefined{
 const origins=join(store,...limits.store.directory);
 let names:readonly string[];
 try{names=readdirSync(origins).sort().slice(0,limits.limits.maximumOrigins);}catch{return undefined;}
 let newest:MissingTargetsReportV1|undefined;
 for(const name of names){
  const report=readMissingTargetsReportV1(join(origins,name,limits.store.recordFile),limits);
  if(report!==undefined&&(newest===undefined||report.atMs>newest.atMs))newest=report;
 }
 if(newest===undefined)return undefined;
 const rows=[...newest.findings.filter(one=>one.holder!==undefined),...newest.findings.filter(one=>one.holder===undefined)].slice(0,limits.limits.maximumReported);
 return {origin:newest.origin,ageSeconds:Math.max(0,Math.floor((nowMs-newest.atMs)/1000)),total:newest.total,rows:rows.map(one=>({kind:one.kind,target:one.target,importer:one.importers[0]!,others:one.importerCount-1,...one.holder===undefined?{}:{holder:one.holder.origin,operation:one.holder.operation}}))};
}
