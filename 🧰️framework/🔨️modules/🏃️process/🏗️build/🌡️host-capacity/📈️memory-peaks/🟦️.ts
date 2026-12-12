import {createHash,randomBytes} from "node:crypto";
import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {basename,join,resolve,win32} from "node:path";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {cargoSubcommandIndexV1} from "../🦀️cargo-grant/🟦️.ts";
import {DISK_RESERVATION_POLICY_V1} from "../💽️disk-reservations/🟦️.ts";
import {hostFloorMegabytesV1,type HostCapacityPolicyV1} from "../📏️decision/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type CargoMemoryTargetV1=Readonly<{scope:string;kind:"check"|"test"|"build";profile:string;packages:readonly string[];selection:readonly string[]}>;
type MemoryPeakSampleV1=Readonly<{version:1;target:CargoMemoryTargetV1;peakMegabytes:number}>;
type MemoryPeakEstimateV1=Readonly<{target:CargoMemoryTargetV1;samples:number;p90Megabytes:number;reservedMegabytes:number}>;
const policy=schema.definitions.Policy.const;
const kinds=schema.definitions.Target.properties.kind.enum as readonly CargoMemoryTargetV1["kind"][];
const aliases:Readonly<Record<string,string>>={c:"check",t:"test",b:"build"};
const selectors=new Set(["--bin","--test","--example","--bench","--exclude","--manifest-path","--target","--config","-Z"]);
const switches=new Set(["--lib","--bins","--tests","--examples","--benches","--all-targets","--all-features","--no-default-features","--no-run","--doc"]);
const ordered=(values:readonly string[]):string[]=>[...new Set(values)].sort();
const executable=(path:string):string=>win32.basename(path).replace(/\.exe$/iu,"").toLowerCase();

/** 🎯 Identifies the Cargo workload before admission, using the repository configuration for `repo cargo` and Cargo's profile for direct invocations. */
export function cargoMemoryTargetV1(command:readonly string[],cwd:string):CargoMemoryTargetV1|undefined{
 const entry=executable(command[0]??""),repo=entry==="repo"&&command[1]==="cargo",boundary=repo?command.indexOf("--"):-1;
 if(entry!=="cargo"&&!repo||repo&&boundary<0)return undefined;
 const argv=command.slice(repo?boundary+1:1),index=cargoSubcommandIndexV1(argv);
 const subcommand=argv[index]??"",kind=kinds.find(value=>value===(aliases[subcommand]??subcommand));
 if(kind===undefined)return undefined;
 const configuration=repo?command.slice(2,boundary).flatMap((arg,at,head)=>arg==="--configuration"?[head[at+1]]:arg.startsWith("--configuration=")?[arg.slice(16)]:[]):[];
 let profile=configuration[0]??(kind==="test"?"test":"dev");
 const packages:string[]=[],selection:string[]=[];
 for(let at=0;at<argv.length;at++){
  if(at===index)continue;
  const arg=argv[at]!;
  if(arg==="--")break;
  const [name,inline]=arg.match(/^(-[pFZ])(?:=)?(.+)$/u)?.slice(1)??(arg.includes("=")?[arg.slice(0,arg.indexOf("=")),arg.slice(arg.indexOf("=")+1)]:[arg]);
  if(name==="--release"||name==="-r"){if(!repo)profile="release";}
  else if(name==="--profile"){const value=inline??argv[++at];if(!repo&&value)profile=value;}
  else if(name==="-p"||name==="--package"){const value=inline??argv[++at];if(value)packages.push(value);}
  else if(name==="-F"||name==="--features"){for(const feature of (inline??argv[++at]??"").split(/[\s,]+/u))if(feature)selection.push(`--features=${feature}`);}
  else if(name!==undefined&&selectors.has(name)){const value=inline??argv[++at];if(value)selection.push(`${name}=${name==="--manifest-path"?resolve(cwd,value):value}`);}
  else if(name==="--all"||name==="--workspace")selection.push("--workspace");
  else if(name!==undefined&&(switches.has(name)||name.startsWith("+")))selection.push(name);
 }
 return {scope:resolve(cwd).normalize("NFC"),kind,profile,packages:ordered(packages),selection:ordered(selection)};
}

function peakOf(history:readonly number[]):number|undefined{
 const sorted=history.slice(-policy.historyKeep).sort((a,b)=>a-b);
 return sorted[Math.ceil(sorted.length*policy.percentile/100)-1];
}
const withMargin=(peak:number):number=>peak+Math.max(policy.minimumMarginMegabytes,Math.ceil(peak*policy.marginPercent/100));

/** 🧮 Reserves the newest samples' nearest-rank p90 plus margin, or the caller's estimate on a cold target. */
export function targetMemoryMegabytesV1(history:readonly number[],fallbackMegabytes:number):number{
 const peak=peakOf(history);
 return peak===undefined?fallbackMegabytes:withMargin(peak);
}

/** 🪫 Caps a learned reservation to the budget a lone request can acquire on this host. */
export function boundedMemoryPeakMegabytesV1(estimate:MemoryPeakEstimateV1,policy:HostCapacityPolicyV1,totalMegabytes:number):number{
 const budget=Math.floor((totalMegabytes-hostFloorMegabytesV1(policy,{totalMegabytes}))*policy.memory.budgetBasisPoints/10000);
 return Math.min(schema.definitions.Sample.properties.peakMegabytes.maximum,Math.max(1,budget),estimate.reservedMegabytes);
}

const ledger=(directory:string):string=>join(directory,DISK_RESERVATION_POLICY_V1.directory,policy.ledgerDirectory);
const targetId=(target:CargoMemoryTargetV1):string=>createHash("sha256").update(JSON.stringify([target.scope,target.kind,target.profile,target.packages,target.selection])).digest("hex").slice(0,32);
const entries=(directory:string):string[]=>{try{return readdirSync(directory);}catch{return [];}};
const samples=(directory:string):string[]=>entries(directory).filter(name=>/^\d{16}-[a-f0-9]{16}\.json$/u.test(name)).sort();

function readEstimate(folder:string):MemoryPeakEstimateV1|undefined{
 const rows=samples(folder).slice(-policy.historyKeep).flatMap(name=>{
  try{
   const row=JSON.parse(readFileSync(join(folder,name),"utf8")) as MemoryPeakSampleV1;
   return validateJsonSchemaSubset(schema.definitions.Sample,row,schema).length===0&&targetId(row.target)===basename(folder)?[row]:[];
  }catch{return [];}
 });
 const target=rows.at(-1)?.target,p90Megabytes=peakOf(rows.map(row=>row.peakMegabytes));
 return target===undefined||p90Megabytes===undefined?undefined:{target,samples:rows.length,p90Megabytes,reservedMegabytes:withMargin(p90Megabytes)};
}

/** 📥 Returns the estimate of a single target for the admission path. */
export function readMemoryPeakEstimateV1(directory:string,target:CargoMemoryTargetV1):MemoryPeakEstimateV1|undefined{
 return readEstimate(join(ledger(directory),targetId(target)));
}

/** 📋 Lists targets with measured history for capacity status. */
export function readMemoryPeakEstimatesV1(directory:string):readonly MemoryPeakEstimateV1[]{
 const root=ledger(directory);
 return entries(root).sort().flatMap(name=>{const row=/^[a-f0-9]{32}$/u.test(name)?readEstimate(join(root,name)):undefined;return row===undefined?[]:[row];});
}

/** 🗣️ Renders one learned reservation in the selected status language. */
export function formatMemoryPeakV1({target,samples,p90Megabytes,reservedMegabytes}:MemoryPeakEstimateV1,language:"en"|"de"):string{
 const values:Readonly<Record<string,string|number>>={label:[target.kind,target.profile,...target.packages,...target.selection].join(" "),scope:target.scope,reserved:reservedMegabytes,p90:p90Megabytes,samples};
 return schema.definitions.Messages.const[language].replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]));
}

/** 💾 Publishes a peak as an independent atomic record so concurrent runs cannot overwrite one another's observations. */
export function recordMemoryPeakV1(directory:string,target:CargoMemoryTargetV1,peakMegabytes:number,endedAtMs:number):void{
 const row:MemoryPeakSampleV1={version:1,target,peakMegabytes};
 if(!Number.isSafeInteger(endedAtMs)||endedAtMs<0||validateJsonSchemaSubset(schema.definitions.Sample,row,schema).length!==0)return;
 const folder=join(ledger(directory),targetId(target)),file=join(folder,`${String(endedAtMs).padStart(16,"0")}-${randomBytes(8).toString("hex")}.json`);
 try{
  mkdirSync(folder,{recursive:true});
  writeFileSync(file+".tmp",JSON.stringify(row),{flag:"wx"});
  renameSync(file+".tmp",file);
  for(const name of samples(folder).slice(0,-policy.historyKeep))rmSync(join(folder,name),{force:true});
 }catch{try{rmSync(file+".tmp",{force:true});}catch{}}
}
