import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {existsSync} from "node:fs";
import {isAbsolute,relative,resolve} from "node:path";
import {journalMachineV1} from "../../📜️change-journal/🟦️.ts";
import {limitsAllRootsV1,limitsCheckV1,limitsFormatV1,type LimitsPortsV1} from "../🟦️.ts";
import {limitsTextV1} from "../📖️texts/🟦️.ts";

/** 🎛️ The seams of the command; tests replace them. */
export type LimitsCommandPortsV1=Readonly<{directory?:string;check?:LimitsPortsV1}>;

/** ▶️ Runs `repo limits [--all | <path>...] [--strict] [--json]`: every limit of the policy in one pass over the named files and folders, so the fix is planned before a build or a landing refuses it: source files near the line limit, compile units near the memory ceiling by recorded peak or by predicted peak, a `Cargo.toml` its `Cargo.lock` does not resolve, a `#[derive(Mutations)]` type the derive refuses or whose leaves own hot values without `retire_cold`. Exit code: 0 nothing over (near is only a warning), 1 something over, or with `--strict` something near, 2 usage. */
export async function runLimitsCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:LimitsCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de";
 const rest=args.filter((argument,at,all)=>argument!=="--lang"&&!argument.startsWith("--lang=")&&all[at-1]!=="--lang");
 const flags=rest.filter(argument=>argument.startsWith("--")),paths=rest.filter(argument=>!argument.startsWith("--")),known=["--all","--strict","--json"];
 if(flags.some(flag=>!known.includes(flag))||flags.includes("--all")===(paths.length>0)){write(limitsTextV1(language,"usage"));return 2;}
 const directory=ports.directory??process.cwd(),relatives:string[]=[];
 for(const path of paths){
  const absolute=isAbsolute(path)?path:existsSync(resolve(directory,path))?resolve(directory,path):resolve(root,path);
  if(!existsSync(absolute)){write(limitsTextV1(language,"path.missing",{path}));return 2;}
  relatives.push(relative(root,absolute));
 }
 const machine=journalMachineV1(root,environment);
 if(machine===undefined&&ports.check?.store===undefined&&ports.check?.peaks===undefined)write(limitsTextV1(language,"machine.missing"));
 const report=limitsCheckV1(root,flags.includes("--all")?limitsAllRootsV1(root):relatives,{...machine===undefined?{}:{store:machine.store},...ports.check});
 if(flags.includes("--json"))write(JSON.stringify(report));
 else for(const line of limitsFormatV1(report,language))write(line);
 return report.counts.over>0||flags.includes("--strict")&&report.counts.near>0?1:0;
}
