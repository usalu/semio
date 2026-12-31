import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {brokenCrateOfV1,type BrokenIndexV1} from "../💥️broken/🟦️.ts";
import {storeGateV1} from "../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {limitsTextFitV1,limitsTextV1,type LimitsTextKeyV1} from "./📖️texts/🟦️.ts";
import {lockCheckV1,type LockFindingV1} from "./🔒️lock/🟦️.ts";
import {modulePathFindingsV1,moduleScopeV1} from "./🧭️module-paths/🟦️.ts";
import {deriveAggregatesV1,deriveContractV1,deriveFindingsV1,type DeriveContractV1} from "./🔁️retire-cold/🟦️.ts";
import {estimateCapacityV1,estimateUnitsV1} from "./📐️estimate/🟦️.ts";
import {limitsCratesOfV1,limitsMeasureCrateV1,limitsReadCrateV1,type LimitsCratePortsV1,type LimitsCrateV1,type LimitsClosureV1} from "./🦀️crates/🟦️.ts";
import {limitsPredictV1,limitsRecordsV1,limitsSplitV1,type LimitsClassV1,type LimitsPredictionV1} from "./🔮️predict/🟦️.ts";
import type {RustAggregateV1} from "./🧾️rust-source/🟦️.ts";
import {debugProbeAlternativeV1,debugProbesOfV1} from "./🐞️probes/🟦️.ts";
import {referenceCheckV1} from "./🔗️references/🟦️.ts";
import {limitsBaseReadV1,limitsMeasureChangeV1,type LimitsBaseV1,type LimitsChangeV1} from "./⚖️judge/🟦️.ts";
import {limitsPathBudgetV1,limitsPathRowsV1} from "./📏️path/🟦️.ts";
import {limitsUnitBudgetV1} from "./👷️worker-class/🟦️.ts";
import {asynchronousLimitsInventoryV1,limitsSourceV1,readLimitsFileV1,synchronousLimitsInventoryV1,type LimitsInventoryV1} from "./📁️inventory/🟦️.ts";

/** 📐️ The closed policy of the limits check: the per-file line limit, the per-unit memory ceiling, the model that predicts a unit before it is built, the lock and derive contracts and the one declared share at which each limit kind warns.
 * @see ./🧬️schema/🔣️.json */
export type LimitsPolicyV1=Readonly<typeof policy>;
/** 🚦️ `ok` below the warning share, `near` from the warning share up to the limit, `over` above it. */
export type LimitsStatusV1="ok"|"near"|"over";
/** 📋️ A measured finding: a source file against the line limit, a crate's source closure against its active line boundary, a compile unit against the memory ceiling (recorded peak) or against its predicted peak, with the share in basis points (10000 = the limit). */
export type LimitsMeasureRowV1=Readonly<{change?:LimitsChangeV1;kind:"lines"|"memory"|"estimate"|"crate"|"predict"|"source-files"|"source-bytes"|"path";subject:string;value:number;limit:number;basisPoints:number;status:LimitsStatusV1;origin?:string;atMs?:number;detail?:Readonly<Record<string,string|number>>}>;
/** 🧯️ A typed finding, over when new or worsened and near when inherited: a `Cargo.lock` that does not resolve its manifest, a `#[derive(Mutations)]` type the derive refuses or that drops a hot value, or a temporary debug probe (a marker, a print macro in library code, a `debugger` statement); it names the file, the item and the facts of its message. */
export type LimitsFindingRowV1=Readonly<{change?:LimitsChangeV1;kind:"lock"|"module"|"derive"|"debug"|"reference";code:string;subject:string;file:string;item:string;status:"near"|"over";detail:Readonly<Record<string,string|number>>;line?:number}>;
/** 📋️ One row of a report. */
export type LimitsRowV1=LimitsMeasureRowV1|LimitsFindingRowV1;
/** 🧾️ What a check found. A check of many crates is paged (`page` of `pages`, the declared number of crates per page, ordered by manifest). */
export type LimitsReportV1=Readonly<{unreadDependants?:number;version:1;rows:readonly LimitsRowV1[];counts:Readonly<{near:number;over:number}>;files:number;manifests:number;aggregates:number;crates:number;peaks:number;truncated?:boolean;page?:number;pages?:number}>;
/** 📈️ The highest recorded memory peak of a compile unit (name with underscores), where it was seen and, from build telemetry, how long the unit took. */
export type LimitsPeakV1=Readonly<{megabytes:number;origin:string;atMs:number;wallMs?:number}>;
/** 🔌️ The seams of a check; tests replace them. `telemetry` is the folder of the unit history (default: the declared folder of the checkout), `toml` reads manifests and locks, `contract` the derive contract. */
export type LimitsPortsV1=Readonly<{store?:string;nowMs?:number;peaks?:ReadonlyMap<string,LimitsPeakV1>;index?:BrokenIndexV1;telemetry?:string;toml?:(text:string)=>unknown;contract?:DeriveContractV1|null;debug?:boolean;pathRoot?:string;removed?:readonly string[];environment?:Readonly<Record<string,string|undefined>>}>;

const rules=policy as LimitsPolicyV1;

/** ✅️ Checks a report against its closed schema; the empty list means valid. */
export function validateLimitsReportV1(value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:"#/definitions/Report"},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** ✅️ Checks a published record of the watcher against its closed schema; the empty list means valid. */
export function validateLimitsPublishedV1(value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:"#/definitions/Published"},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🔢️ The lines of a text: every line feed, plus the last line when it has no line feed (`wc -l` plus one for an unterminated last line). */
export function limitsLinesV1(text:string):number{
 let count=0;
 for(let at=text.indexOf("\n");at>=0;at=text.indexOf("\n",at+1))count++;
 return text.length>0&&!text.endsWith("\n")?count+1:count;
}

/** 🚦️ The status of a value against a limit in integer arithmetic: `near` from the warning share, `over` above the limit. */
export function limitsStatusV1(value:number,limit:number,warnBasisPoints:number):LimitsStatusV1{
 return value>limit?"over":value*10000>=limit*warnBasisPoints?"near":"ok";
}

const share=(value:number,limit:number):number=>Math.round(value*10000/limit);
const posix=(path:string):string=>path.split(sep).join("/");

/** 📜️ Whether a path is a source file the line limit applies to (declared extensions; declaration files and excluded folders are not). */
export const limitsIsSourceV1=limitsSourceV1;

/** 🚶️ Returns one bounded physical inventory ordered by checkout-relative path. */
export function limitsFilesV1(root:string,paths:readonly string[],limits:LimitsPolicyV1=rules):Readonly<{files:readonly string[];manifests:readonly string[];truncated:boolean}>{
 const {files,manifests,truncated}=synchronousLimitsInventoryV1(root,paths,limits);
 return {files,manifests,truncated};
}

const mergePeaks=(...maps:readonly ReadonlyMap<string,LimitsPeakV1>[]):ReadonlyMap<string,LimitsPeakV1>=>{
 const out=new Map<string,LimitsPeakV1>();
 for(const map of maps)for(const [name,peak] of map){const known=out.get(name);if(known===undefined||peak.megabytes>known.megabytes)out.set(name,peak);}
 return out;
};

/** 📈️ The memory peaks recorded by the host wardens of every machine in the fleet store (`v1/origins/<origin>/memory.json`, `lastAlarms` with a ceiling or a unit name), the highest per compile unit, none older than the declared age; unreadable files are skipped. */
export function limitsPeaksV1(store:string,nowMs:number,limits:LimitsPolicyV1=rules):ReadonlyMap<string,LimitsPeakV1>{
 const peaks=new Map<string,LimitsPeakV1>(),directory=join(store,...limits.store.directory);let origins:string[]=[];
 if(!storeGateV1.open(store))return peaks;
 try{origins=readdirSync(directory).sort();}catch{return peaks;}
 for(const origin of origins){
  let alarms:{atMs?:number;megabytes?:number;owner?:string;ceiling?:{unit?:string}}[]=[];
  try{alarms=JSON.parse(readFileSync(join(directory,origin,limits.store.memoryFile),"utf8")).lastAlarms??[];}catch{continue;}
  for(const alarm of alarms){
   const name=/--crate-name\s+([A-Za-z0-9_]+)/u.exec(String(alarm.owner??""))?.[1]??String(alarm.ceiling?.unit??"").split("|")[0],atMs=Number(alarm.atMs??0);
   if(name===undefined||name===""||typeof alarm.megabytes!=="number"||nowMs-atMs>limits.memory.maximumAgeDays*86400_000)continue;
   const known=peaks.get(name);
   if(known===undefined||alarm.megabytes>known.megabytes)peaks.set(name,{megabytes:Math.round(alarm.megabytes),origin,atMs});
  }
 }
 return peaks;
}

/** ⏱️ The peaks and times measured by builds: every `units-*.jsonl` of the build telemetry folder, one row per compiled unit (`peakRssBytes`, `wallMs`, `atMs`, the unit name behind `@` in its key), the highest peak per unit, none older than the declared age; unreadable files and lines are skipped. */
export function limitsTelemetryPeaksV1(directory:string,nowMs:number,limits:LimitsPolicyV1=rules):ReadonlyMap<string,LimitsPeakV1>{
 const peaks=new Map<string,LimitsPeakV1>();let names:string[]=[];
 try{names=readdirSync(directory).filter(name=>name.startsWith(limits.telemetry.prefix)&&name.endsWith(limits.telemetry.suffix)&&name.length>limits.telemetry.prefix.length+limits.telemetry.suffix.length).sort();}catch{return peaks;}
 for(const name of names){
  let source="";
  try{if(statSync(join(directory,name)).size>limits.telemetry.maximumBytes)continue;source=readFileSync(join(directory,name),"utf8");}catch{continue;}
  for(const line of source.split("\n")){
   if(line.length===0)continue;
   let row:{key?:string;peakRssBytes?:number;wallMs?:number;atMs?:number};
   try{row=JSON.parse(line);}catch{continue;}
   const head=String(row.key??"").split("|")[0]??"",unit=head.includes("@")?head.split("@")[1]!:head,atMs=Number(row.atMs??0);
   if(unit===""||typeof row.peakRssBytes!=="number"||nowMs-atMs>limits.memory.maximumAgeDays*86400_000)continue;
   const megabytes=Math.round(row.peakRssBytes/1048576),known=peaks.get(unit);
   if(known===undefined||megabytes>known.megabytes)peaks.set(unit,{megabytes,origin:"telemetry",atMs,...typeof row.wallMs==="number"?{wallMs:row.wallMs}:{}});
  }
 }
 return peaks;
}

const order=(a:LimitsRowV1,b:LimitsRowV1):number=>(a.status===b.status?0:a.status==="over"?-1:1)||rank(b)-rank(a)||(a.subject<b.subject?-1:a.subject>b.subject?1:0);
const isFinding=(row:LimitsRowV1):row is LimitsFindingRowV1=>row.kind==="lock"||row.kind==="module"||row.kind==="derive"||row.kind==="debug"||row.kind==="reference";
const rank=(row:LimitsRowV1):number=>isFinding(row)?Number.MAX_SAFE_INTEGER:row.basisPoints;
const finding=(kind:"lock"|"module"|"derive"|"debug"|"reference",row:Readonly<{code:string;file:string;item:string;detail:Readonly<Record<string,string|number>>;line?:number}>):LimitsFindingRowV1=>({kind,code:row.code,subject:row.file+" "+row.item,file:row.file,item:row.item,status:"over",detail:row.detail,...row.line===undefined?{}:{line:row.line}});

/** 🔍️ Checks changed files against every limit in one pass, with typed findings: every source file at the warning share of the line limit; every compile unit that owns a changed Rust file at its warning share of the memory ceiling by recorded peak (wardens and build telemetry, never guessed); every unit holding a changed `#[derive(Mutations)]` aggregate whose predicted peak (variants times the declared cost) reaches its warning share while no peak is recorded; every temporary debug probe (the markers `[DEBUG]`, `CLOSEDIAG`, `TEMPDIAG`, `VPHASE` and `TRACE-`, `dbg!` and the print macros of library code, a `debugger` statement); every changed `Cargo.toml` the `Cargo.lock` does not resolve; every `#[derive(Mutations)]` type the derive refuses or that would silently drop a hot value. Rows are sorted over before near, findings first, then by share. */
export function limitsCheckV1(root:string,paths:readonly string[],ports:LimitsPortsV1={},limits:LimitsPolicyV1=rules):LimitsReportV1{
 const check=limitsFilesCheckV1(root,synchronousLimitsInventoryV1(root,paths,limits),ports,limits,undefined,paths);
 for(;;){const next=check.next();if(next.done)return next.value.report;}
}

function* limitsFilesCheckV1(root:string,inventory:LimitsInventoryV1,ports:LimitsPortsV1,limits:LimitsPolicyV1,signal?:AbortSignal,named:readonly string[]=[]):Generator<number,Readonly<{report:LimitsReportV1;crates:ReadonlySet<string>}>>{
 const {files,manifests,truncated}=inventory,rows:LimitsRowV1[]=[],found:{file:string;aggregate:RustAggregateV1}[]=[],visited=new Set<string>();
 const contract=ports.contract===undefined?deriveContractV1(root):ports.contract??undefined,probeCache=new Map<string,boolean>();
 const add=(file:string,text:string):void=>{
  if(visited.has(file))return;
  visited.add(file);
  for(const aggregate of deriveAggregatesV1(text)){
   found.push({file,aggregate});
   for(const one of deriveFindingsV1(root,file,aggregate,contract,limits.excludedSegments))rows.push(finding("derive",one));
  }
 };
 for(const [at,file] of files.entries()){
  signal?.throwIfAborted();
  if(at>0&&at%128===0)yield at;
  const bytes=readLimitsFileV1(root,file,limits.limits.maximumFileBytes);
  if(bytes===null)continue;
  const text=Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("utf8");
  const value=limitsLinesV1(text),status=limitsStatusV1(value,limits.lines.maximum,limits.warnBasisPoints.lines);
  if(status!=="ok")rows.push({kind:"lines",subject:file,value,limit:limits.lines.maximum,basisPoints:share(value,limits.lines.maximum),status});
  if(file.endsWith(".rs"))add(file,text);
  if(ports.debug!==false)for(const hit of debugProbesOfV1(file,text,{root,cache:probeCache}))rows.push(finding("debug",{code:hit.rule,file,item:hit.item,line:hit.line,detail:{alternative:debugProbeAlternativeV1(file)}}));
 }
 if(contract!==undefined)for(const file of files){
  if(!file.endsWith(".rs"))continue;
  for(let directory=posix(dirname(file));directory!==""&&directory!==".";directory=posix(dirname(directory))){
   const candidate=directory+"/"+contract.aggregateSource;
   if(visited.has(candidate))continue;
   signal?.throwIfAborted();
   const bytes=readLimitsFileV1(root,candidate,limits.limits.maximumFileBytes);
   if(bytes===null){visited.add(candidate);continue;}
   add(candidate,Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("utf8"));
  }
 }
 const now=ports.nowMs??Date.now(),telemetry=ports.telemetry??join(root,...limits.telemetry.directory);
 const recorded=ports.peaks??(ports.store===undefined?new Map<string,LimitsPeakV1>():limitsPeaksV1(ports.store,now,limits));
 const peaks=mergePeaks(recorded,limitsTelemetryPeaksV1(telemetry,now,limits)),crates=new Set<string>();
 const admitted=new Set([...files,...manifests]);
 const rust=inventory.inputs.filter(row=>row.directory||admitted.has(row.path)&&limits.memory.rustExtensions.some(extension=>row.path.endsWith(extension)));
 if(rust.length&&peaks.size>0){
  const owners=new Set<string>(),index=ports.index;
  for(const {path,directory:folder} of rust){
   signal?.throwIfAborted();
   if(index!==undefined){
    const direct=brokenCrateOfV1(folder?path+"/_":path,index);
    if(direct!==undefined)owners.add(direct.crate);
    if(folder)for(const [directory,name] of index.byDirectory)if(path===""||directory.startsWith(path+"/"))owners.add(name);
   }
   else{
    const direct=limitsCratesOfV1(root,path,ports,limits,1)[0];
    if(direct!==undefined)owners.add(direct.name);
    if(folder)for(const manifest of manifests.filter(one=>path===""||one.startsWith(path+"/"))){const below=limitsReadCrateV1(root,manifest,ports);if(below!==undefined)owners.add(below.name);}
   }
  }
  for(const crate of owners){
   crates.add(crate);
   const peak=peaks.get(crate.replace(/-/gu,"_"));
   if(peak===undefined)continue;
   const budget=limitsUnitBudgetV1(crate).megabytes,status=limitsStatusV1(peak.megabytes,budget,limits.warnBasisPoints.memory);
   if(status!=="ok")rows.push({kind:"memory",subject:crate,value:peak.megabytes,limit:budget,basisPoints:share(peak.megabytes,budget),status,origin:peak.origin,atMs:peak.atMs,...peak.wallMs===undefined?{}:{detail:{seconds:Math.round(peak.wallMs/1000)}}});
  }
 }
 for(const unit of estimateUnitsV1(root,found)){
  crates.add(unit.unit);
  const budget=limitsUnitBudgetV1(unit.unit).megabytes,status=limitsStatusV1(unit.megabytes,budget,limits.warnBasisPoints.estimate);
  if(status==="ok"||peaks.has(unit.unit.replace(/-/gu,"_")))continue;
  rows.push({kind:"estimate",subject:unit.unit,value:unit.megabytes,limit:budget,basisPoints:share(unit.megabytes,budget),status,detail:{variants:unit.variants,weighted:unit.weighted,aggregates:unit.aggregates.join(", "),base:limits.estimate.baseMegabytes,rate:limits.estimate.megabytesPerThousandVariants/1000,capacity:estimateCapacityV1(limits.memory.ceilingMegabytes,limits.estimate)}});
 }
 const locks:readonly LockFindingV1[]=manifests.length?lockCheckV1(root,manifests,ports.toml===undefined?{}:{toml:ports.toml}):[];
 for(const one of locks)rows.push(finding("lock",one));
 for(const one of modulePathFindingsV1(root,moduleScopeV1(root,files,ports.removed,limits),limits))rows.push(finding("module",one));
 for(const one of limitsPathRowsV1(root,named,limits,signal,limitsPathBudgetV1(ports.pathRoot??root,ports.environment)))rows.push(one);
 rows.sort(order);
 const counts={near:rows.filter(row=>row.status==="near").length,over:rows.filter(row=>row.status==="over").length};
 return {report:{version:1,rows:rows.slice(0,limits.limits.maximumRows),counts,files:files.length,manifests:manifests.length,aggregates:found.length,crates:crates.size,peaks:peaks.size,...truncated||rows.length>limits.limits.maximumRows?{truncated:true}:{}},crates};
}

/** 🔌️ The seams of a full check: those of the file check plus those of the crate measurement. */
export type LimitsRunPortsV1=LimitsPortsV1&LimitsCratePortsV1&Readonly<{references?:boolean;base?:LimitsBaseV1;page?:number;signal?:AbortSignal;progress?:(measured:number,total:number)=>void;inventoryProgress?:(phase:"listing"|"checking",visited:number)=>void;inventory?:(paths:readonly string[],signal?:AbortSignal)=>Promise<LimitsInventoryV1|undefined>}>;

const largest=(closure:LimitsClosureV1):string=>closure.files.slice(0,rules.crate.largestFiles).map(file=>`${file.path} (${file.lines})`).join(", ");

/** 🦀️ The crates a check looks at: for a changed Rust file every crate above it whose source closure holds it, for a folder every crate below it and every crate above it whose closure holds one of its Rust files, for a manifest that crate; each measured once, at most the declared number. */
async function limitsCratesV1(root:string,inventory:LimitsInventoryV1,ports:LimitsRunPortsV1,limits:LimitsPolicyV1):Promise<Readonly<{measured:readonly Readonly<{crate:LimitsCrateV1;closure:LimitsClosureV1}>[];page:number;pages:number}>>{
 const wanted=new Map<string,{crate:LimitsCrateV1;scopes:Set<string>;files:Set<string>;whole:boolean}>(),sources=new Set(inventory.files.filter(path=>path.endsWith(".rs")));
 const want=(crate:LimitsCrateV1|undefined,path?:string,directory=false):void=>{
  if(crate===undefined)return;
  const row=wanted.get(crate.manifest)??{crate,scopes:new Set<string>(),files:new Set<string>(),whole:false};
  if(path===undefined)row.whole=true;
  else (directory?row.scopes:row.files).add(path);
  wanted.set(crate.manifest,row);
 };
 for(const manifest of inventory.manifests){ports.signal?.throwIfAborted();want(limitsReadCrateV1(root,manifest,ports));}
 for(const {path,directory} of inventory.inputs){
  ports.signal?.throwIfAborted();
  if(directory||sources.has(path))for(const crate of limitsCratesOfV1(root,path,ports,limits))want(crate,path,directory);
 }
 const measured:{crate:LimitsCrateV1;closure:LimitsClosureV1}[]=[],ordered=[...wanted.values()].sort((a,b)=>a.crate.manifest<b.crate.manifest?-1:a.crate.manifest>b.crate.manifest?1:0),pages=Math.max(1,Math.ceil(ordered.length/limits.crate.maximumCrates)),page=Math.min(Math.max(1,ports.page??1),pages),slice=ordered.slice((page-1)*limits.crate.maximumCrates,page*limits.crate.maximumCrates);
 for(const [at,row] of slice.entries()){
  if(ports.signal?.aborted)break;
  ports.progress?.(at,slice.length);
  if(ports.signal?.aborted)break;
  let closure;
  try{closure=await limitsMeasureCrateV1(root,row.crate,ports);}
  catch(error){if(ports.signal?.aborted)break;throw error;}
  if(ports.signal?.aborted)break;
  if(closure!==undefined&&(row.whole||[...closure.members].some(file=>row.files.has(file)||sources.has(file)&&[...row.scopes].some(path=>path===""||file.startsWith(path+"/")))))measured.push({crate:row.crate,closure});
 }
 return {measured,page,pages};
}

/** ⚖️ Turns every row the change did not cause or enlarge into an inherited warning: the same measures and findings are taken of the tree as it was. */
async function limitsJudgeV1(root:string,rows:readonly LimitsRowV1[],crates:readonly LimitsCrateV1[],inventory:LimitsInventoryV1,ports:LimitsRunPortsV1,base:LimitsBaseV1,limits:LimitsPolicyV1):Promise<readonly LimitsRowV1[]>{
 const read=limitsBaseReadV1(root,base),text=(bytes:Uint8Array):string=>Buffer.from(bytes).toString("utf8");
 const key=(kind:string,code:string,file:string,item:string):string=>[kind,code,file,item].join(" ");
 const older=new Set<string>(),changed=[...base.keys()];
 const keep=(kind:"lock"|"module"|"derive"|"debug"|"reference",found:readonly Readonly<{code:string;file:string;item:string}>[]):void=>{for(const one of found)older.add(key(kind,one.code,one.file,one.item));};
 if(rows.some(row=>row.kind==="module"))keep("module",modulePathFindingsV1(root,[...new Set([...moduleScopeV1(root,inventory.files,ports.removed,limits),...changed])],limits,read));
 if(rows.some(row=>row.kind==="lock"))keep("lock",lockCheckV1(root,inventory.manifests,{...ports.toml===undefined?{}:{toml:ports.toml},read}));
 if(rows.some(row=>row.kind==="reference"))keep("reference",referenceCheckV1(root,[...inventory.files,...inventory.manifests,...ports.removed??[]],ports,limits,base).findings);
 const contract=ports.contract===undefined?deriveContractV1(root):ports.contract??undefined;
 for(const file of changed){
  const bytes=base.get(file);
  if(bytes===null||bytes===undefined||!file.endsWith(".rs"))continue;
  for(const aggregate of deriveAggregatesV1(text(bytes)))keep("derive",deriveFindingsV1(root,file,aggregate,contract,limits.excludedSegments));
  keep("debug",debugProbesOfV1(file,text(bytes),{root,cache:new Map()}).map(hit=>({code:hit.rule,file,item:hit.item})));
 }
 const size=(file:string):number=>readLimitsFileV1(root,file,limits.limits.maximumFileBytes)?.length??0;
 const grew=changed.reduce((sum,file)=>sum+size(file)-(base.get(file)?.length??0),0)>0;
 const closures=new Map<string,LimitsClosureV1|undefined>(),before=async(name:string):Promise<LimitsClosureV1|undefined>=>{
  if(!closures.has(name)){const crate=crates.find(one=>one.name===name);closures.set(name,crate===undefined?undefined:await limitsMeasureCrateV1(root,crate,{...ports,read:async path=>read(posix(relative(root,path)))}));}
  return closures.get(name);
 };
 const judged:LimitsRowV1[]=[];
 for(const row of rows){
  if(row.status!=="over"){judged.push(row);continue;}
  let change:LimitsChangeV1;
  if(isFinding(row))change=older.has(key(row.kind,row.code,row.file,row.item))||(row.kind==="derive"||row.kind==="debug")&&!base.has(row.file)?"inherited":"new";
  else if(row.kind==="lines"){const old=base.get(row.subject);change=old===null?"new":limitsMeasureChangeV1(row.value,row.limit,old===undefined?row.value:limitsLinesV1(text(old)));}
  else if(row.kind==="path")change=base.get(row.subject)===null?"new":"inherited";
  else if(row.kind==="source-files"||row.kind==="source-bytes"||row.kind==="crate"){
   const axis=row.kind==="source-files"?"files":row.kind==="source-bytes"?"bytes":"lines";
   change=limitsMeasureChangeV1(row.value,row.limit,(await before(row.subject))?.source[axis]?.value);
  }
  else change=grew?"worsened":"inherited";
  judged.push({...row,change,status:change==="inherited"?"near":"over"});
 }
 return judged;
}

/** 🔍️ The whole check: everything `limitsCheckV1` finds plus, for every crate that owns a changed Rust file, folder or manifest, its source closure against the active line boundary the compiler admission refuses at (the gate's own counter and comparison, warned from the declared share) and its predicted compile peak against the declared ceiling, with the split that brings it below the memory ceiling. A crate without a recorded compile is predicted from the calibrated model, one with records from its own peaks grown with its lines. */
export async function limitsRunV1(root:string,paths:readonly string[],ports:LimitsRunPortsV1={},limits:LimitsPolicyV1=rules):Promise<LimitsReportV1>{
 const inventory=await ports.inventory?.(paths,ports.signal)??await asynchronousLimitsInventoryV1(root,paths,limits,ports.signal,visited=>ports.inventoryProgress?.("listing",visited));
 const check=limitsFilesCheckV1(root,inventory,ports,limits,ports.signal,paths);
 let result=check.next();
 while(!result.done){
  ports.inventoryProgress?.("checking",result.value);
  await new Promise<void>(resolve=>setImmediate(resolve));
  result=check.next();
 }
 const {report,crates:known}=result.value,{measured:crates,page,pages}=await limitsCratesV1(root,inventory,ports,limits),now=ports.nowMs??Date.now(),records=crates.length?limitsRecordsV1(ports.telemetry??join(root,...limits.telemetry.directory),now,limits):new Map(),extra:LimitsRowV1[]=[];
 for(const {crate,closure} of crates){
  for(const [axis,kind] of [["files","source-files"],["bytes","source-bytes"],["lines","crate"]] as const){
   const peak=closure.source[axis];
   if(peak===undefined)continue;
   const {value,limit,entry,set,files,largest}=peak,status=limitsStatusV1(value,limit,limits.warnBasisPoints.crate);
   if(status!=="ok")extra.push({kind,subject:crate.name,value,limit,basisPoints:share(value,limit),status,detail:{unit:entry,set,...files===undefined?{}:{files},...largest===undefined?{}:{largest}}});
  }
  const name=crate.name.replace(/-/gu,"_"),predictions=(["host","wasm32"] as readonly LimitsClassV1[]).map((targetClass):LimitsPredictionV1=>limitsPredictV1({targetClass,lines:closure.lines,dependencies:crate.dependencies,history:records.get(name+"|"+targetClass)??[]}));
  const worst=predictions.reduce((a,b)=>b.megabytes>a.megabytes?b:a),budget=Math.max(limits.predict.ceilingMegabytes,limitsUnitBudgetV1(crate.name).megabytes),predicted=limitsStatusV1(worst.megabytes,budget,limits.warnBasisPoints.predict);
  if(predicted==="ok")continue;
  const split=limitsSplitV1(worst.megabytes,closure.lines,limits.predict.classes[worst.targetClass].baseMegabytes,limits.memory.ceilingMegabytes);
  extra.push({kind:"predict",subject:crate.name,value:worst.megabytes,limit:budget,basisPoints:share(worst.megabytes,budget),status:predicted,detail:{source:worst.source,class:worst.targetClass,lines:closure.lines,dependencies:crate.dependencies,parts:split.parts,partLines:split.partLines,target:limits.memory.ceilingMegabytes,largest:largest(closure)}});
 }
 const references=ports.references===true?referenceCheckV1(root,[...inventory.files,...inventory.manifests,...ports.removed??[]],ports):undefined;
 for(const one of references?.findings??[])extra.push(finding("reference",one));
 const judged=ports.base===undefined?[...report.rows,...extra]:await limitsJudgeV1(root,[...report.rows,...extra],crates.map(one=>one.crate),inventory,ports,ports.base,limits);
 const rows=[...judged].sort(order),counts={near:rows.filter(row=>row.status==="near").length,over:rows.filter(row=>row.status==="over").length};
 return {...report,...references?.unread?{unreadDependants:references.unread}:{},rows:rows.slice(0,limits.limits.maximumRows),counts,crates:new Set([...known,...crates.map(one=>one.crate.name)]).size,...report.truncated===true||ports.signal?.aborted||rows.length>limits.limits.maximumRows?{truncated:true}:{},...pages>1?{page,pages}:{}};
}

/** 🖨️ Renders a report in one language: a head with the counts, one line per finding and, when nothing is near, the clean line. */
export function limitsFormatV1(report:LimitsReportV1,language:"en"|"de",limits:LimitsPolicyV1=rules):readonly string[]{
 const warn={warnLines:limits.warnBasisPoints.lines/100,warnMemory:limits.warnBasisPoints.memory/100,warnEstimate:limits.warnBasisPoints.estimate/100},lines:string[]=[];
 const common={...warn,lines:limits.lines.maximum,memory:limits.memory.ceilingMegabytes,files:report.files,manifests:report.manifests,crates:report.crates};
 const paged=report.pages===undefined?[]:[limitsTextV1(language,"pages",{page:report.page??1,pages:report.pages,maximum:limits.crate.maximumCrates})];
 if(!report.rows.length)return [limitsTextV1(language,"clean",common),...report.unreadDependants===undefined?[]:[limitsTextV1(language,"dependants.unread",{unread:report.unreadDependants})],...report.truncated===true?[limitsTextV1(language,"truncated")]:[],...paged];
 lines.push(limitsTextV1(language,"head",{...common,over:report.counts.over,near:report.counts.near,peaks:report.peaks,aggregates:report.aggregates}));
 for(const row of report.rows){
  const status=limitsTextV1(language,row.change==="inherited"?"status.inherited":row.status==="over"?"status.over":"status.near");
  if(isFinding(row)){lines.push("  "+limitsTextFitV1(language,`${row.kind}.${row.code}` as LimitsTextKeyV1,{...row.detail,status,file:row.file,item:row.item,line:row.line??0}));continue;}
  const values={status,subject:row.subject,value:row.value,limit:row.limit,percent:Math.round(row.basisPoints/100),origin:row.origin??"?",...row.detail};
  lines.push("  "+limitsTextFitV1(language,`row.${row.kind}` as LimitsTextKeyV1,values));
 }
 if(report.truncated===true)lines.push(limitsTextV1(language,"truncated"));
 if(report.unreadDependants!==undefined)lines.push(limitsTextV1(language,"dependants.unread",{unread:report.unreadDependants}));
 return [...lines,...paged];
}

/** 🛑️ The findings a landing refuses because a build refuses them later: every module finding of the declared kinds and every lock finding of the declared codes (`consistency` of the policy); the other lock findings only warn. */
export const limitsRefusalsV1=(report:LimitsReportV1,limits:LimitsPolicyV1=rules):readonly LimitsFindingRowV1[]=>report.rows.filter((row):row is LimitsFindingRowV1=>isFinding(row)&&row.status==="over"&&(limits.consistency.refusedKinds.includes(row.kind)||row.kind==="lock"&&limits.consistency.refusedLockCodes.includes(row.code)));

/** 📈️ The folder of the build telemetry of a checkout. */
export const limitsTelemetryDirectoryV1=(root:string,limits:LimitsPolicyV1=rules):string=>join(root,...limits.telemetry.directory);

/** 🗺️ The default source roots for `--all`. */
export const limitsAllRootsV1=(root:string,limits:LimitsPolicyV1=rules):readonly string[]=>limits.roots.filter(name=>existsSync(join(root,name)));
