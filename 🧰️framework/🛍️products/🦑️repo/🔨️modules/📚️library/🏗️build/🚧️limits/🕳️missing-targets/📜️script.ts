#!/usr/bin/env bun
/** 🔭️ `scan`: reads the tree once and lists the missing targets; with `--store` and `--origin` it also asks the journals who has them and publishes the report that `repo fleet status` reads. It reports only.
 * @see ./🟦️.ts */
import {resolve} from "node:path";
import {resolveLanguageV1} from "../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";
import {missingTargetHoldersV1,missingTargetsScanV1,missingTargetsTextV1,writeMissingTargetsReportV1,type MissingTargetsReportV1} from "./🟦️.ts";

const args=process.argv.slice(2),option=(name:string)=>args.find(value=>value.startsWith(`--${name}=`))?.slice(name.length+3);
const asked=args.some(value=>value.startsWith("--language")),languages:readonly ("en"|"de")[]=asked?[resolveLanguageV1(["en","de"] as const,args,process.env).language]:["en","de"];
const say=(key:Parameters<typeof missingTargetsTextV1>[1],values:Record<string,string|number>={})=>{for(const language of languages)console.error(missingTargetsTextV1(language,key,values));};
const store=option("store"),origin=option("origin");
if(args[0]!=="scan"||(store===undefined)!==(origin===undefined)){say("usage");process.exit(2);}
const control=new AbortController();
process.on("SIGINT",()=>control.abort());process.on("SIGTERM",()=>control.abort());
const root=resolve(option("root")??process.cwd()),began=Date.now();
const scanned=await missingTargetsScanV1(root,{signal:control.signal,progress:(done,total)=>say("scan.progress",{done,total})});
const findings=store===undefined?scanned.findings:await missingTargetHoldersV1(store,scanned.findings,Date.now(),control.signal);
const report:MissingTargetsReportV1={version:1,origin:origin??"local",atMs:Date.now(),milliseconds:Date.now()-began,files:scanned.files,total:findings.length,findings};
if(store!==undefined)writeMissingTargetsReportV1(store,report);
if(args.includes("--json"))console.log(JSON.stringify(report));
else for(const row of findings)for(const language of languages)console.log(missingTargetsTextV1(language,"scan.row",{importer:row.importers[0]!,target:row.target,count:row.importerCount}));
say("scan.done",{count:findings.length,files:report.files,seconds:Math.round(report.milliseconds/1000)});
