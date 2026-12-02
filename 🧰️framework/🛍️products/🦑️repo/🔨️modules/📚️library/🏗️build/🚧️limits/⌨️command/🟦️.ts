import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {existsSync} from "node:fs";
import {isAbsolute,relative,resolve} from "node:path";
import {journalMachineV1,journalSettleV1} from "../../📜️change-journal/🟦️.ts";
import {limitsAllRootsV1,limitsFormatV1,limitsRunV1,type LimitsRunPortsV1} from "../🟦️.ts";
import {limitsTextV1} from "../📖️texts/🟦️.ts";
import {limitsWatchV1,type LimitsWatchPortsV1} from "../👁️watch/🟦️.ts";

/** 🎛️ The seams of the command; tests replace them. */
export type LimitsCommandPortsV1=Readonly<{directory?:string;check?:LimitsRunPortsV1;watch?:LimitsWatchPortsV1}>;

/** ▶️ Runs `repo limits [--all | <path>... | --watch] [--strict] [--json]` (`--watch` stays resident: it checks what this machine saves, quiet for a moment, and publishes and prints the warnings, never blocking a save): every limit of the policy in one pass over the named files and folders, so the fix is planned before a build or a landing refuses it: source files near the line limit, crates near the active line boundary the compiler admission refuses at, crates whose predicted compile peak nears 2 GB (with the split that fixes it), compile units near the memory ceiling by recorded peak or by predicted peak, a `Cargo.toml` its `Cargo.lock` does not resolve, a `#[derive(Mutations)]` type the derive refuses or whose leaves own hot values without `retire_cold`. Exit code: 0 nothing over (near is only a warning), 1 something over, or with `--strict` something near, 2 usage. */
export async function runLimitsCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:LimitsCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de";
 const rest=args.filter((argument,at,all)=>argument!=="--lang"&&!argument.startsWith("--lang=")&&all[at-1]!=="--lang"&&argument!=="--page"&&all[at-1]!=="--page"),pageAt=args.indexOf("--page"),page=pageAt<0?1:Number(args[pageAt+1]);
 if(pageAt>=0&&!(Number.isInteger(page)&&page>=1)){write(limitsTextV1(language,"usage"));return 2;}
 const flags=rest.filter(argument=>argument.startsWith("--")),paths=rest.filter(argument=>!argument.startsWith("--")),known=["--all","--strict","--json","--watch"];
 const settle=async():Promise<void>=>{const skipped=await journalSettleV1(root,environment);if(skipped!==undefined)write(skipped[language]);};
 if(flags.includes("--watch")){
  await settle();
  const resident=journalMachineV1(root,environment);
  if(flags.length!==1||paths.length){write(limitsTextV1(language,"usage"));return 2;}
  if(resident===undefined){write(limitsTextV1(language,"machine.missing"));return 2;}
  await limitsWatchV1({root,origin:resident.origin,store:resident.store},{notice:write,languages:[language],...ports.watch});
  return 0;
 }
 if(flags.some(flag=>!known.includes(flag))||flags.includes("--all")===(paths.length>0)){write(limitsTextV1(language,"usage"));return 2;}
 const directory=ports.directory??process.cwd(),relatives:string[]=[];
 for(const path of paths){
  const absolute=isAbsolute(path)?path:existsSync(resolve(directory,path))?resolve(directory,path):resolve(root,path);
  if(!existsSync(absolute)){write(limitsTextV1(language,"path.missing",{path}));return 2;}
  relatives.push(relative(root,absolute));
 }
 await settle();
 const machine=journalMachineV1(root,environment);
 if(machine===undefined&&ports.check?.store===undefined&&ports.check?.peaks===undefined)write(limitsTextV1(language,"machine.missing"));
 const control=new AbortController(),report=await limitsRunV1(root,flags.includes("--all")?limitsAllRootsV1(root):relatives,{page,signal:ports.watch?.signal??control.signal,progress:(measured,total)=>{if(total>=50&&measured%50===0&&measured>0)write(limitsTextV1(language,"progress",{measured,total}));},...machine===undefined?{}:{store:machine.store},...ports.check});
 if(flags.includes("--json"))write(JSON.stringify(report));
 else for(const line of limitsFormatV1(report,language))write(line);
 return report.counts.over>0||flags.includes("--strict")&&report.counts.near>0?1:0;
}
