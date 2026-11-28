import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {join,relative,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {brokenCrateOfV1,brokenIndexCratesV1,type BrokenIndexV1} from "../💥️broken/🟦️.ts";
import {limitsTextV1} from "./📖️texts/🟦️.ts";

/** 📐️ The closed policy of the limits check: the per-file line limit, the per-unit memory ceiling and the share at which both warn.
 * @see ./🧬️schema/🔣️.json */
export type LimitsPolicyV1=Readonly<typeof policy>;
/** 🚦️ `ok` below the warning share, `near` from the warning share up to the limit, `over` above it. */
export type LimitsStatusV1="ok"|"near"|"over";
/** 📋️ One finding: a source file against the line limit or a compile unit against the memory ceiling, with the share in basis points (10000 = the limit). */
export type LimitsRowV1=Readonly<{kind:"lines"|"memory";subject:string;value:number;limit:number;basisPoints:number;status:LimitsStatusV1;origin?:string;atMs?:number}>;
/** 🧾️ What a check found. */
export type LimitsReportV1=Readonly<{version:1;rows:readonly LimitsRowV1[];counts:Readonly<{near:number;over:number}>;files:number;crates:number;peaks:number;truncated?:boolean}>;
/** 📈️ The highest recorded memory peak of a compile unit (name with underscores) and where it was seen. */
export type LimitsPeakV1=Readonly<{megabytes:number;origin:string;atMs:number}>;
/** 🔌️ The seams of a check; tests replace them. */
export type LimitsPortsV1=Readonly<{store?:string;nowMs?:number;peaks?:ReadonlyMap<string,LimitsPeakV1>;index?:BrokenIndexV1}>;

const rules=policy as LimitsPolicyV1;

/** ✅️ Checks a report against its closed schema; the empty list means valid. */
export function validateLimitsReportV1(value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:"#/definitions/Report"},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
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
export function limitsIsSourceV1(path:string,limits:LimitsPolicyV1=rules):boolean{
 const excluded=new Set(limits.excludedSegments);
 return limits.lines.extensions.some(extension=>path.endsWith(extension))&&!path.endsWith(".d.ts")&&!path.endsWith(".d.mts")&&!path.split("/").some(segment=>excluded.has(segment));
}

/** 🚶️ The source files at or below the given checkout-relative paths (a file as is, a folder as every source below it), in sorted order; at most the declared number. */
export function limitsFilesV1(root:string,paths:readonly string[],limits:LimitsPolicyV1=rules):Readonly<{files:readonly string[];truncated:boolean}>{
 const files=new Set<string>(),excluded=new Set(limits.excludedSegments);let truncated=false;
 const walk=(directory:string):void=>{
  let entries;try{entries=readdirSync(join(root,directory),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   if(excluded.has(entry.name))continue;
   const path=directory===""?entry.name:directory+"/"+entry.name;
   if(entry.isDirectory())walk(path);
   else if(limitsIsSourceV1(path,limits)){if(files.size>=limits.limits.maximumFiles){truncated=true;return;}files.add(path);}
  }
 };
 for(const given of paths){
  const path=posix(given).replace(/^\.\//u,"").replace(/\/+$/u,"");
  let stats;try{stats=statSync(join(root,path));}catch{continue;}
  if(stats.isDirectory())walk(path);else if(limitsIsSourceV1(path,limits))files.add(path);
 }
 return {files:[...files].sort(),truncated};
}

/** 📈️ The memory peaks recorded by the host wardens of every machine in the fleet store (`v1/origins/<origin>/memory.json`, `lastAlarms` with a ceiling or a unit name), the highest per compile unit, none older than the declared age; unreadable files are skipped. */
export function limitsPeaksV1(store:string,nowMs:number,limits:LimitsPolicyV1=rules):ReadonlyMap<string,LimitsPeakV1>{
 const peaks=new Map<string,LimitsPeakV1>(),directory=join(store,...limits.store.directory);let origins:string[]=[];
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

/** 🔍️ Checks changed source files against both limits: every source file with at least the warning share of the line limit, and every compile unit that owns a changed Rust file with a recorded peak at least at the warning share of the memory ceiling (no recorded peak means no row, never a guess). Rows are sorted over before near, then by share. */
export function limitsCheckV1(root:string,paths:readonly string[],ports:LimitsPortsV1={},limits:LimitsPolicyV1=rules):LimitsReportV1{
 const {files,truncated}=limitsFilesV1(root,paths,limits),rows:LimitsRowV1[]=[];
 for(const file of files){
  let text:string;
  try{if(statSync(join(root,file)).size>limits.limits.maximumFileBytes)continue;text=readFileSync(join(root,file),"utf8");}catch{continue;}
  const value=limitsLinesV1(text),status=limitsStatusV1(value,limits.lines.maximum,limits.lines.warnBasisPoints);
  if(status!=="ok")rows.push({kind:"lines",subject:file,value,limit:limits.lines.maximum,basisPoints:share(value,limits.lines.maximum),status});
 }
 const peaks=ports.peaks??(ports.store===undefined?new Map<string,LimitsPeakV1>():limitsPeaksV1(ports.store,ports.nowMs??Date.now(),limits)),crates=new Set<string>();
 const rust=paths.map(posix).filter(path=>limits.memory.rustExtensions.some(extension=>path.endsWith(extension))||!/\.[A-Za-z0-9]+$/u.test(path));
 if(rust.length&&peaks.size>0){
  const index=ports.index??brokenIndexCratesV1(root);
  const owners=new Set<string>();
  for(const path of rust){
   const folder=!/\.[A-Za-z0-9]+$/u.test(path),direct=brokenCrateOfV1(folder?path+"/_":path,index);
   if(direct!==undefined)owners.add(direct.crate);
   if(folder)for(const [directory,name] of index.byDirectory)if(directory.startsWith(path+"/"))owners.add(name);
  }
  for(const crate of owners){
   crates.add(crate);
   const peak=peaks.get(crate.replace(/-/gu,"_"));
   if(peak===undefined)continue;
   const status=limitsStatusV1(peak.megabytes,limits.memory.ceilingMegabytes,limits.memory.warnBasisPoints);
   if(status!=="ok")rows.push({kind:"memory",subject:crate,value:peak.megabytes,limit:limits.memory.ceilingMegabytes,basisPoints:share(peak.megabytes,limits.memory.ceilingMegabytes),status,origin:peak.origin,atMs:peak.atMs});
  }
 }
 rows.sort((a,b)=>(a.status===b.status?0:a.status==="over"?-1:1)||b.basisPoints-a.basisPoints||(a.subject<b.subject?-1:a.subject>b.subject?1:0));
 const counts={near:rows.filter(row=>row.status==="near").length,over:rows.filter(row=>row.status==="over").length};
 return {version:1,rows:rows.slice(0,limits.limits.maximumRows),counts,files:files.length,crates:crates.size,peaks:peaks.size,...truncated||rows.length>limits.limits.maximumRows?{truncated:true}:{}};
}

/** 🖨️ Renders a report in one language: a head with the counts, one line per finding and, when nothing is near, the clean line. */
export function limitsFormatV1(report:LimitsReportV1,language:"en"|"de",limits:LimitsPolicyV1=rules):readonly string[]{
 const warn=limits.lines.warnBasisPoints/100,lines:string[]=[];
 if(!report.rows.length)return [limitsTextV1(language,"clean",{warn,lines:limits.lines.maximum,memory:limits.memory.ceilingMegabytes,files:report.files,crates:report.crates})];
 lines.push(limitsTextV1(language,"head",{over:report.counts.over,near:report.counts.near,warn,lines:limits.lines.maximum,memory:limits.memory.ceilingMegabytes,files:report.files,crates:report.crates,peaks:report.peaks}));
 for(const row of report.rows){
  const common={status:limitsTextV1(language,row.status==="over"?"status.over":"status.near"),subject:row.subject,value:row.value,limit:row.limit,percent:Math.round(row.basisPoints/100)};
  lines.push("  "+(row.kind==="lines"?limitsTextV1(language,"row.lines",common):limitsTextV1(language,"row.memory",{...common,origin:row.origin??"?"})));
 }
 if(report.truncated===true)lines.push(limitsTextV1(language,"truncated",{maximum:limits.limits.maximumRows}));
 return lines;
}

/** 🗺️ The default source roots for `--all`. */
export const limitsAllRootsV1=(root:string,limits:LimitsPolicyV1=rules):readonly string[]=>limits.roots.filter(name=>existsSync(join(root,name)));
