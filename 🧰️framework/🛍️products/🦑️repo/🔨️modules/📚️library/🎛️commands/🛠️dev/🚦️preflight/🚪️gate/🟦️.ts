import {resolveLanguageV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {preflightLinesV1,preflightPortsV1,preflightV1,type PreflightPortsV1} from "../🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../../🌱️birth/📨️playground-request/🟦️.ts";
import type {PreflightFindingV1} from "../🟦️.ts";
import {preflightTextV1} from "../📖️texts/🟦️.ts";

/** 🔁️ Defers only a stale catalogue finding when the selected launch owns live readmission. */
export function deferredFindingV1(args:readonly string[],row:PreflightFindingV1):boolean{
 const request=rootDevPlaygroundRequestV1(args);
 return request!==null&&!args.includes("--check")&&!request.serveExisting&&!request.sourceCutDigest&&!request.rendererSourceCutDigest&&row.check==="catalog"&&row.code==="withheld";
}

/** 🚪️ Runs the preflight for `dev playground <variant> <renderer> <profile> …` in front of a start: with `--check` it answers with the exit status of the report and nothing starts, otherwise a refusal stops the start and `undefined` lets it go on. A command this is no start of is let through. */
export async function preflightGateV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv=process.env,write:(line:string)=>void=console.log,ports:PreflightPortsV1=preflightPortsV1,signal?:AbortSignal):Promise<number|undefined>{
 signal?.throwIfAborted();
 const [first,second,variant,renderer,profile]=args,check=args.includes("--check");
 if(first!=="dev"||second!=="playground")return undefined;
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de";
 if(variant===undefined||renderer===undefined||profile!=="prototype"&&profile!=="release"){if(!check)return undefined;write(preflightTextV1(language,"usage"));return 2;}
 const report=await preflightV1(root,{variant,renderer,profile},ports,line=>write(preflightTextV1(language,"running",{check:line})),undefined,signal);
 const displayed=check?report:{...report,findings:report.findings.map(row=>deferredFindingV1(args,row)?{...row,severity:"warn" as const}:row)};
 for(const line of preflightLinesV1(displayed,language))write(line);
 const refused=report.findings.some(row=>row.severity==="refuse"&&(check||!deferredFindingV1(args,row)));
 return check?refused?1:0:refused?1:undefined;
}
