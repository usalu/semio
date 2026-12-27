import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {existsSync} from "node:fs";
import {isAbsolute,relative,resolve} from "node:path";
import {journalMachineV1,journalSettleV1} from "../../📜️change-journal/🟦️.ts";
import {limitsAllRootsV1,limitsFormatV1,limitsRunV1,type LimitsRunPortsV1} from "../🟦️.ts";
import {limitsTextV1} from "../📖️texts/🟦️.ts";
import {limitsBaseOfFolderV1,limitsBaseOfJournalV1,type LimitsBaseV1} from "../⚖️judge/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import {limitsWatchV1,type LimitsWatchPortsV1} from "../👁️watch/🟦️.ts";
import {limitsRelativeV1} from "../📁️inventory/🟦️.ts";
import {nativeLimitsInventoryV1} from "../📁️inventory/📡️worker/🟦️.ts";
import {nativeSourceMaterializerV1} from "../../📥️source/🔏️closure/🧱️materialization/🟦️.ts";
import {receiveOrOpenScriptProcessInvocationV1,withScriptInvocationSignalV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🎛️ The seams of the command; tests replace them. */
export type LimitsCommandPortsV1=Readonly<{directory?:string;check?:LimitsRunPortsV1;watch?:LimitsWatchPortsV1;notice?:(line:string)=>void;production?:boolean;original?:ScriptInvocation}>;

/** ▶️ Runs `repo limits [--all | <path>... | --watch] [--strict] [--json]` (`--watch` stays resident: it checks what this machine saves, quiet for a moment, and publishes and prints the warnings, never blocking a save): every limit of the policy in one pass over the named files and folders, so the fix is planned before a build or a landing refuses it: source files near the line limit, crates near the active line boundary the compiler admission refuses at, crates whose predicted compile peak nears 2 GB (with the split that fixes it), compile units near the memory ceiling by recorded peak or by predicted peak, a `Cargo.toml` its `Cargo.lock` does not resolve, a `#[derive(Mutations)]` type the derive refuses or whose leaves own hot values without `retire_cold`. Exit code: 0 nothing over (near is only a warning), 1 something over, or with `--strict` something near, 2 usage. */
export async function runLimitsCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:LimitsCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de";
 const json=args.includes("--json"),notice=json ? ports.notice??(line=>process.stderr.write(line+"\n")) : write;
 const rest=args.filter((argument,at,all)=>argument!=="--language"&&!argument.startsWith("--language=")&&all[at-1]!=="--language"&&argument!=="--page"&&all[at-1]!=="--page"),pageAt=args.indexOf("--page"),page=pageAt<0?1:Number(args[pageAt+1]);
 if(pageAt>=0&&!(Number.isInteger(page)&&page>=1)){notice(limitsTextV1(language,"usage"));return 2;}
 const valued=(name:string):string|undefined=>rest.find(argument=>argument.startsWith(name+"="))?.slice(name.length+1);
 const folder=valued("--base"),since=valued("--since"),sinceMs=since===undefined?Date.now()-policy.gate.sinceMinutes*60000:/^\d+$/u.test(since)?Number(since):Date.parse(since);
 const flags=rest.filter(argument=>argument.startsWith("--")&&!argument.startsWith("--base=")&&!argument.startsWith("--since=")),paths=rest.filter(argument=>!argument.startsWith("--")),known=["--all","--strict","--json","--watch","--gate"];
 const settle=async():Promise<void>=>{const skipped=await journalSettleV1(root,environment);if(skipped!==undefined)notice(skipped[language]);};
 if(flags.includes("--watch")){
  await settle();
  const resident=journalMachineV1(root,environment);
  if(flags.length!==1||paths.length){notice(limitsTextV1(language,"usage"));return 2;}
  if(resident===undefined){write(limitsTextV1(language,"machine.missing"));return 2;}
  await limitsWatchV1({root,origin:resident.origin,store:resident.store},{notice:write,languages:[language],...ports.watch});
  return 0;
 }
 if(flags.some(flag=>!known.includes(flag))||flags.includes("--all")===(paths.length>0)){notice(limitsTextV1(language,"usage"));return 2;}
 const gate=flags.includes("--gate"),directory=ports.directory??process.cwd(),relatives:string[]=[],removed:string[]=[];
 if(gate&&flags.includes("--all")||!gate&&(folder!==undefined||since!==undefined)||Number.isNaN(sinceMs)){notice(limitsTextV1(language,"usage"));return 2;}
 for(const path of paths){
  const absolute=isAbsolute(path)?path:existsSync(resolve(directory,path))?resolve(directory,path):resolve(root,path);
  const selected=limitsRelativeV1(relative(root,absolute));
  if(selected===undefined){notice(limitsTextV1(language,"path.outside",{path}));return 2;}
  if(!existsSync(absolute)){if(gate){removed.push(selected);continue;}notice(limitsTextV1(language,"path.missing",{path}));return 2;}
  relatives.push(selected);
 }
 await settle();
 const machine=journalMachineV1(root,environment);
 if(machine===undefined&&ports.check?.store===undefined&&ports.check?.peaks===undefined)notice(limitsTextV1(language,"machine.missing"));
 let base:LimitsBaseV1|undefined;
 if(gate){
  const named=[...relatives,...removed];
  if(folder!==undefined)base=limitsBaseOfFolderV1(resolve(directory,folder),named);
  else if(machine===undefined)notice(limitsTextV1(language,"base.missing"));
  else{
   const found=await limitsBaseOfJournalV1(root,machine,named,sinceMs);
   base=found.base;
   if(found.unknown.length)notice(limitsTextV1(language,"base.unknown",{paths:found.unknown.join(", ")}));
  }
 }
 const control=new AbortController(),signal=ports.check?.signal??ports.watch?.signal??control.signal,stop=()=>control.abort();
 const selected=flags.includes("--all")?limitsAllRootsV1(root):relatives;
 const check=(inventory?:LimitsRunPortsV1["inventory"], ownedSignal=signal)=>limitsRunV1(root,selected,{
  page,progress:(measured,total)=>{if(total>=50&&measured%50===0&&measured>0)notice(limitsTextV1(language,"progress",{measured,total}));},
  inventoryProgress:(phase,visited)=>{if(visited%1024===0)notice(limitsTextV1(language,phase==="listing"?"inventory.listing":"inventory.checking",{visited}));},
  ...machine===undefined?{}:{store:machine.store},...gate?{references:true,removed,...base===undefined?{}:{base}}:{},...ports.check,signal:ownedSignal,...inventory===undefined?{}:{inventory},
 });
 if(ports.production){process.once("SIGINT",stop);process.once("SIGTERM",stop);}
 try{
  const executable=ports.production?nativeSourceMaterializerV1(root,environment):undefined;
  const withInventory=(executable:string,original:ScriptInvocation)=>withScriptInvocationSignalV1(original,signal,invocation=>check(async paths=>{
   notice(limitsTextV1(language,"inventory.native"));
   return nativeLimitsInventoryV1(executable,root,paths,invocation);
  },invocation.control.signal));
  const report=executable===undefined?await check():ports.original?await withInventory(executable,ports.original):await receiveOrOpenScriptProcessInvocationV1(environment,"repository:limits",original=>withInventory(executable,original));
  signal.throwIfAborted();
  if(json)write(JSON.stringify(report));
  else for(const line of limitsFormatV1(report,language))write(line);
  return report.counts.over>0||flags.includes("--strict")&&report.counts.near>0?1:0;
 }catch(error){if(signal.aborted)return 130;throw error;}
 finally{if(ports.production){process.off("SIGINT",stop);process.off("SIGTERM",stop);}}
}

/** 🚪️ Binds the public light command to its native inventory and terminal signal. */
export function runLimitsDoorCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void):Promise<number>{
 return runLimitsCliV1(root,args,environment,write,{production:true});
}
