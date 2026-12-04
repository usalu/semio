import {createInterface} from "node:readline/promises";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {collectFleetFactsV1,FLEET_READERS_V1,type FleetReadersV1} from "../📥️readers/🟦️.ts";
import {filterFleetReportV1,fleetTextV1,formatFleetReportV1,formatFleetSummaryV1,renderFleetJsonV1,selectFleetSectionsV1,summarizeFleetReportV1,summarizeFleetV1,validateFleetReportV1,validateFleetSelectionV1,validateFleetSummaryV1,type FleetFactsV1,type FleetLanguageV1,type FleetSourceV1} from "../🟦️.ts";
import {readNativeFleetV1} from "../📥️readers/🦀️native/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📝️ The closed arguments of `repo fleet status`: `detail` asks for the full report, `origin` and `section` select a part of it (and imply the detail view). */
export type FleetArgumentsV1=Readonly<{json:boolean;limit:number;detail:boolean;origin?:string;section?:string}>;
const DEFAULT_LIMIT=20,both=(key:string,values:Readonly<Record<string,string|number>>={}):string=>fleetTextV1("en",key,values)+"\n"+fleetTextV1("de",key,values);

/** 🧷️ Reads the options of `repo fleet status` (`--json`, `--detail`, `--origin=<id>`, `--section=<name>`, `--limit=<n>`); the global `--lang <en|de>` / `--lang=<en|de>` is consumed here as it is for the language resolution (`--language` is no flag of `repo`), every unknown or repeated option is refused in both languages. */
export function fleetArgumentsV1(args:readonly string[]):FleetArgumentsV1{
 if(args[0]!=="status")throw Error(both("error.syntax"));
 let json=false,detail=false,limit=DEFAULT_LIMIT,origin:string|undefined,section:string|undefined;const seen=new Set<string>();
 for(let at=1;at<args.length;at++){
  const argument=args[at]!;
  if(argument.startsWith("--lang="))continue;
  const separator=argument.indexOf("="),name=separator<0?argument:argument.slice(0,separator);
  const takesValue=["--origin","--section","--limit","--lang"].includes(name);
  if(!takesValue&&separator>=0)throw Error(both("error.syntax"));
  const value=separator>=0?argument.slice(separator+1):takesValue?args[++at]:undefined;
  if(takesValue&&(value===undefined||value===""||(separator<0&&value.startsWith("-"))))throw Error(both("error.syntax"));
  if(name==="--lang")continue;
  if(seen.has(name)||!["--json","--detail","--limit","--origin","--section"].includes(name))throw Error(both("error.syntax"));
  seen.add(name);
  if(name==="--json")json=true;
  else if(name==="--detail")detail=true;
  else if(name==="--origin"){origin=value!;}
  else if(name==="--section"){section=value!;const known=schema.definitions.Policy.const.summary.sections;if(!known.includes(section))throw Error(both("error.section",{section,list:known.join(", ")}));}
  else{const rows=Number(value),maximum=schema.definitions.Policy.const.runs.maximumRows;if(!Number.isSafeInteger(rows)||rows<1||rows>maximum)throw Error(both("error.limit",{maximum}));limit=rows;}
 }
 return Object.freeze({json,limit,detail,...origin===undefined?{}:{origin},...section===undefined?{}:{section}});
}

/** 🎛️ What the command touches besides the checkout: the readers, the clock and the output; tests replace them. */
export type FleetCommandPortsV1=Readonly<{readers?:FleetReadersV1;now?:()=>number;hostname?:Readonly<{interactive?:boolean;answer?:(question:string)=>Promise<string>;run?:(command:string,args:readonly string[])=>Promise<number>;platform?:string}>;refuse?:(text:string)=>void}>;

/** 📝️ Lets the native report format only observations already admitted by the fleet's readers. */
async function renderNativeWorkerReport(facts:FleetFactsV1,parsed:FleetArgumentsV1,language:FleetLanguageV1,environment:NodeJS.ProcessEnv):Promise<string[]|undefined>{
 const executable=environment.SEMIO_FLEET_NATIVE_READER;
 if(executable===undefined||environment.SEMIO_FLEET_NATIVE_WORKER_REPORT!=="1"||parsed.section!=="workers"||parsed.origin!==undefined&&!facts.workers?.rows.some(row=>row.origin===parsed.origin))return undefined;
 const {maximumInputBytes,maximumOutputBytes,maximumRows}=schema.definitions.NativeWorkerReportPolicy.const;
 if((facts.workers?.rows.length??0)>maximumRows)return undefined;
 const input=JSON.stringify({version:1,language,format:parsed.json?"json":"text",origin:parsed.origin??null,workers:facts.workers??null,memory:facts.memory?.origins??{}});
 if(Buffer.byteLength(input)>maximumInputBytes)return undefined;
 const lines:string[]=[];
 let bytes=0;
 const done=await profilePhaseV1("tool.fleet.workers.native-report",()=>readNativeFleetV1<{type:"line";line:string}>({
  executable,section:"worker-report",store:facts.workspace,nowMs:facts.atMs,input,
 },frame=>{
  if(frame.type!=="line"||typeof frame.line!=="string")return;
  bytes+=Buffer.byteLength(frame.line)+1;
  if(bytes<=maximumOutputBytes+1)lines.push(frame.line);
 }));
 if(!done||bytes>maximumOutputBytes+1)return undefined;
 profileMarkV1("tool.fleet.workers.native-report.accepted",String(bytes));
 return lines;
}

/** ▶️ Runs `repo fleet status [--json] [--detail] [--origin=<id>] [--section=<name>] [--limit=<n>]`: reads the existing status readers in parallel, aggregates, validates the report against its closed schema and prints by default the summary (under 16 KB) as compact text in the chosen language or as one JSON document; the full report is behind `--detail`, a part of it behind `--origin` and `--section`. It takes no lease, loads no graph and writes nothing. */
export async function runFleetCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:FleetCommandPortsV1={}):Promise<number>{
  if(args[0]==="run"){const {runFleetRunCliV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts");return runFleetRunCliV1(root,args,environment,write);}
  if(args[0]==="collect"){const {runFleetCollectCliV1}=await import("../../🧺️fleet-collect/⌨️command/🟦️.ts");return runFleetCollectCliV1(root,args,environment,write);}
  if(args[0]==="clean"){const {runFleetCleanCliV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts");return runFleetCleanCliV1(root,args,environment,write);}
  if(args[0]==="schedule"){const {runHealthCliV1}=await import("../../🏥️compile-health/⌨️command/🟦️.ts");return runHealthCliV1(root,args,environment,write);}
  if(args[0]==="broken"){const {runBrokenCliV1}=await import("../../💥️broken/⌨️command/🟦️.ts");return runBrokenCliV1(root,args.slice(1),environment,write);}
  if(args[0]==="hostname"){
  const language:FleetLanguageV1=resolveLanguageV1(["en","de"] as const,args,environment).language,rest=args.slice(1).filter((argument,at,all)=>argument!=="--lang"&&!argument.startsWith("--lang=")&&all[at-1]!=="--lang");
  if(rest.length!==1||rest[0]!=="apply")throw Error(both("error.syntax"));
  const {runTopologyCommandAsyncV1}=await import("../../../../🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts"),{fleetAddressTextV1}=await import("../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts"),own=ports.hostname??{};
  const refusal=fleetAddressTextV1("en","hostname.tty")+"\n"+fleetAddressTextV1("de","hostname.tty");
  const confirm=async(question:string):Promise<boolean>=>{
   if(!(own.interactive??Boolean(process.stdin.isTTY)))throw Error(refusal);
   if(own.answer!==undefined)return /^(y|yes|j|ja)$/iu.test((await own.answer(question)).trim());
   const lines=createInterface({input:process.stdin,output:process.stdout});
   try{return /^(y|yes|j|ja)$/iu.test((await lines.question(question)).trim());}finally{lines.close();}
  };
  const result=await runTopologyCommandAsyncV1(["hostname","--root",root,"--lang",language],{platform:own.platform??process.platform,signal:new AbortController().signal,progress:write,environment,confirm,...own.run===undefined?{}:{run:own.run}}).catch((error:unknown)=>{if(error instanceof Error&&error.message===refusal){(ports.refuse??console.error)(refusal);return {text:"",exitCode:2};}throw error;});
  if(result.text!=="")write(result.text);
  return result.exitCode;
 }
 const parsed=fleetArgumentsV1(args),language:FleetLanguageV1=resolveLanguageV1(["en","de"] as const,args,environment).language,now=ports.now??Date.now;
 const sectionReaders=parsed.section!==undefined?(schema.definitions.Policy.const.summary.sectionReaders as Readonly<Record<string,readonly string[]>>)[parsed.section]:undefined;
 const readers=sectionReaders===undefined||parsed.origin===undefined?sectionReaders:[...new Set([...sectionReaders,...schema.definitions.Policy.const.summary.originReaders])];
 const workerOrigin=parsed.section==="workers"?parsed.origin:undefined;
 const context={root,environment,language,now,origin:parsed.origin,workerOrigin},read=ports.readers??FLEET_READERS_V1;
 const began=performance.now(),timeout=schema.definitions.Policy.const.readers.timeoutMilliseconds;
 let facts=await collectFleetFactsV1(context,read,undefined,(workerOrigin===undefined?readers:sectionReaders) as readonly FleetSourceV1["id"][]|undefined);
 if(workerOrigin!==undefined&&!facts.workers?.rows.some(row=>row.origin===workerOrigin)){
  const lookup=schema.definitions.Policy.const.summary.originReaders.filter(id=>!sectionReaders!.includes(id)) as readonly FleetSourceV1["id"][];
  const other=await collectFleetFactsV1(context,read,Math.max(1,timeout-(performance.now()-began)),lookup);
  facts={...facts,...other,sources:[...facts.sources,...other.sources]};
 }
 const native=await renderNativeWorkerReport(facts,parsed,language,environment);
 if(native!==undefined){
  const failure=facts.sources.find(source=>!source.ok&&(sectionReaders??[]).includes(source.id)),absent=failure!==undefined&&facts.workers===undefined;
  if(failure)(ports.refuse??console.error)(fleetTextV1(language,absent?"error.absent":"error.partial",{section:"workers",reason:failure.error??"?"}));
  if(parsed.json)write(native.join("\n"));else for(const line of native)write(line);
  return absent?1:0;
 }
 const report=summarizeFleetV1(facts,language),problems=validateFleetReportV1(report);
 if(problems.length>0)throw Error(fleetTextV1(language,"error.invalid",{details:problems.slice(0,3).join("; ")}));
 if(!parsed.detail&&parsed.origin===undefined&&parsed.section===undefined){
  const summary=summarizeFleetReportV1(report,parsed.limit),invalid=validateFleetSummaryV1(summary);
  if(invalid.length>0)throw Error(fleetTextV1(language,"error.invalid",{details:invalid.slice(0,3).join("; ")}));
  if(parsed.json)write(renderFleetJsonV1(summary));
  else{
   for(const line of formatFleetSummaryV1(language,summary))write(line);
   const {readRemoteRunningV1,remoteRunningDirectoryV1,remoteRunningLineV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/📋️registry/🟦️.ts"),running=readRemoteRunningV1(remoteRunningDirectoryV1(root),{now:now()});
   if(running.length>0){write(language==="en"?"Remote operations running:":"Laufende entfernte Operationen:");for(const row of running)write("  "+remoteRunningLineV1(language,row,now()));}
  }
  return 0;
 }
 const view=parsed.origin===undefined?report:filterFleetReportV1(report,parsed.origin),sections=parsed.section===undefined?undefined:new Set([parsed.section]);
 const failed=parsed.section===undefined?undefined:report.sources.find(source=>!source.ok&&(sectionReaders??[parsed.section]).includes(source.id)),absent=failed===undefined||(report as Record<string,unknown>)[parsed.section!]!==undefined?undefined:failed;
 if(failed!==undefined)(ports.refuse??console.error)(fleetTextV1(language,absent===undefined?"error.partial":"error.absent",{section:parsed.section!,reason:failed.error??"?"}));
 if(parsed.json&&parsed.origin===undefined&&parsed.section===undefined)write(JSON.stringify(report,null,2));
 else if(parsed.json){
  const selection=selectFleetSectionsV1(view,parsed.section===undefined?schema.definitions.Policy.const.summary.sections:[parsed.section],parsed.origin),invalid=validateFleetSelectionV1(selection);
  if(invalid.length>0)throw Error(fleetTextV1(language,"error.invalid",{details:invalid.slice(0,3).join("; ")}));
  write(JSON.stringify(selection,null,2));
 }
 else for(const line of formatFleetReportV1(language,view,parsed.limit,sections))write(line);
 return absent===undefined?0:1;
}
