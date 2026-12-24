import {createInterface} from "node:readline/promises";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {hostsRequestedV1} from "../🖥️hosts/🟦️.ts";
import {collectFleetFactsV1,FLEET_READERS_V1,type FleetReadersV1} from "../📥️readers/🟦️.ts";
import {filterFleetReportV1,fleetTextV1,formatFleetReportV1,formatFleetSummaryV1,renderFleetJsonV1,selectFleetSectionsV1,summarizeFleetReportV1,summarizeFleetV1,validateFleetReportV1,validateFleetSelectionV1,validateFleetSummaryV1,type FleetFactsV1,type FleetLanguageV1,type FleetSourceV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📝️ The closed arguments of `repo fleet status`: `detail` asks for the full report, `origin` and `section` select a part of it (and imply the detail view). */
export type FleetArgumentsV1=Readonly<{json:boolean;limit:number;detail:boolean;origin?:string;section?:string}>;
const DEFAULT_LIMIT=20,both=(key:string,values:Readonly<Record<string,string|number>>={}):string=>fleetTextV1("en",key,values)+"\n"+fleetTextV1("de",key,values);

/** 🧷️ Reads the options of `repo fleet status` (`--json`, `--detail`, `--origin=<id>`, `--section=<name>`, `--limit=<n>`); the global `--language <en|de>` / `--language=<en|de>` is consumed here as it is for the language resolution (`--language` is no flag of `repo`), every unknown or repeated option is refused in both languages. */
export function fleetArgumentsV1(args:readonly string[]):FleetArgumentsV1{
 if(args[0]!=="status")throw Error(both("error.syntax"));
 let json=false,detail=false,limit=DEFAULT_LIMIT,origin:string|undefined,section:string|undefined;const seen=new Set<string>();
 for(let at=1;at<args.length;at++){
  const argument=args[at]!;
  if(argument.startsWith("--language="))continue;
  const separator=argument.indexOf("="),name=separator<0?argument:argument.slice(0,separator);
  const takesValue=["--origin","--section","--limit","--language"].includes(name);
  if(!takesValue&&separator>=0)throw Error(both("error.syntax"));
  const value=separator>=0?argument.slice(separator+1):takesValue?args[++at]:undefined;
  if(takesValue&&(value===undefined||value===""||(separator<0&&value.startsWith("-"))))throw Error(both("error.syntax"));
  if(name==="--language")continue;
  if(seen.has(name)||!["--json","--detail","--limit","--origin","--section"].includes(name))throw Error(both("error.syntax"));
  seen.add(name);
  if(name==="--json")json=true;
  else if(name==="--detail")detail=true;
  else if(name==="--origin"){origin=value!;}
  else if(name==="--section"){section=value!;const known=schema.definitions.Policy.const.summary.sections,delegated=schema.definitions.Policy.const.summary.delegatedSections;if(!known.includes(section)&&!delegated.includes(section as never))throw Error(both("error.section",{section,list:[...known,...delegated].join(", ")}));}
  else{const rows=Number(value),maximum=schema.definitions.Policy.const.runs.maximumRows;if(!Number.isSafeInteger(rows)||rows<1||rows>maximum)throw Error(both("error.limit",{maximum}));limit=rows;}
 }
 return Object.freeze({json,limit,detail,...origin===undefined?{}:{origin},...section===undefined?{}:{section}});
}

/** 🎛️ What the command touches besides the checkout: the readers, the clock and the output; tests replace them. */
export type FleetCommandPortsV1=Readonly<{readers?:FleetReadersV1;now?:()=>number;hostname?:Readonly<{interactive?:boolean;answer?:(question:string)=>Promise<string>;run?:(command:string,args:readonly string[])=>Promise<number>;platform?:string}>;refuse?:(text:string)=>void}>;

/** 🎯️ The sections that observe one origin: those a reader of `Policy.summary.originReaders` feeds; every other section is local to the machine that runs the command. */
export function originScopedSectionsV1():readonly string[]{
 const summary=schema.definitions.Policy.const.summary,readers=summary.sectionReaders as Readonly<Record<string,readonly string[]>>;
 return Object.keys(readers).filter(section=>readers[section]!.some(reader=>summary.originReaders.includes(reader)));
}

/** 🎯️ Whether a section observes one origin (see `originScopedSectionsV1`). */
export const originScopedSectionV1=(section:string):boolean=>originScopedSectionsV1().includes(section);

/** ▶️ Runs `repo fleet status [--json] [--detail] [--origin=<id>] [--section=<name>] [--limit=<n>]`: reads the existing status readers in parallel, aggregates, validates the report against its closed schema and prints by default the summary (under 16 KB) as compact text in the chosen language or as one JSON document; the full report is behind `--detail`, a part of it behind `--origin` and `--section`. It takes no lease, loads no graph and writes nothing. */
export async function runFleetCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:FleetCommandPortsV1={}):Promise<number>{
  if(args[0]==="run"){const {runFleetRunCliV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts");return runFleetRunCliV1(root,args,environment,write);}
  if(args[0]==="collect"){const {runFleetCollectCliV1}=await import("../../🧺️fleet-collect/⌨️command/🟦️.ts");return runFleetCollectCliV1(root,args,environment,write);}
  if(args[0]==="clean"){const {runFleetCleanCliV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts");return runFleetCleanCliV1(root,args,environment,write);}
  if(args[0]==="schedule"){const {runHealthCliV1}=await import("../../🏥️compile-health/⌨️command/🟦️.ts");return runHealthCliV1(root,args,environment,write);}
  if(args[0]==="mesh"){const {runFleetMeshCliV1}=await import("../🕸️mesh/⌨️command/🟦️.ts");return runFleetMeshCliV1(args.slice(1),environment,write);}
  if(args[0]==="why-not-ready"){const {runFleetWhyNotReadyCliV1}=await import("../🩺️why-not-ready/⌨️command/🟦️.ts");return runFleetWhyNotReadyCliV1(root,args.slice(1),environment,write);}
  if(args[0]==="agents"){const {runFleetAgentsCliV1}=await import("../../../../📮️agent-mesh/⌨️command/🟦️.ts");return runFleetAgentsCliV1(root,args.slice(1),environment,write);}
  if(args[0]==="broken"){const {runBrokenCliV1}=await import("../../💥️broken/⌨️command/🟦️.ts");return runBrokenCliV1(root,args.slice(1),environment,write);}
  if(hostsRequestedV1(args)){const {runFleetHostsCliV1}=await import("../🖥️hosts/⌨️command/🟦️.ts");return runFleetHostsCliV1(root,args,environment,write,{...ports.now===undefined?{}:{now:ports.now},...ports.refuse===undefined?{}:{refuse:ports.refuse}});}
  if(args[0]==="hostname"){
  const language:FleetLanguageV1=resolveLanguageV1(["en","de"] as const,args,environment).language,rest=args.slice(1).filter((argument,at,all)=>argument!=="--language"&&!argument.startsWith("--language=")&&all[at-1]!=="--language");
  if(rest.length!==1||rest[0]!=="apply")throw Error(both("error.syntax"));
  const {runTopologyCommandAsyncV1}=await import("../../../../🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts"),{fleetAddressTextV1}=await import("../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts"),own=ports.hostname??{};
  const refusal=fleetAddressTextV1("en","hostname.tty")+"\n"+fleetAddressTextV1("de","hostname.tty");
  const confirm=async(question:string):Promise<boolean>=>{
   if(!(own.interactive??Boolean(process.stdin.isTTY)))throw Error(refusal);
   if(own.answer!==undefined)return /^(y|yes|j|ja)$/iu.test((await own.answer(question)).trim());
   const lines=createInterface({input:process.stdin,output:process.stdout});
   try{return /^(y|yes|j|ja)$/iu.test((await lines.question(question)).trim());}finally{lines.close();}
  };
  const result=await runTopologyCommandAsyncV1(["hostname","--root",root,"--language",language],{platform:own.platform??process.platform,signal:new AbortController().signal,progress:write,environment,confirm,...own.run===undefined?{}:{run:own.run}}).catch((error:unknown)=>{if(error instanceof Error&&error.message===refusal){(ports.refuse??console.error)(refusal);return {text:"",exitCode:2};}throw error;});
  if(result.text!=="")write(result.text);
  return result.exitCode;
 }
 const parsed=fleetArgumentsV1(args),language:FleetLanguageV1=resolveLanguageV1(["en","de"] as const,args,environment).language,now=ports.now??Date.now;
 const sectionReaders=parsed.section!==undefined?(schema.definitions.Policy.const.summary.sectionReaders as Readonly<Record<string,readonly string[]>>)[parsed.section]:undefined;
 const readers=sectionReaders===undefined||parsed.origin===undefined?sectionReaders:[...new Set([...sectionReaders,...schema.definitions.Policy.const.summary.originReaders])];
 if(parsed.origin!==undefined&&parsed.section!==undefined&&sectionReaders!==undefined&&!originScopedSectionV1(parsed.section)){const values={section:parsed.section,list:originScopedSectionsV1().join(", ")};throw Error(fleetTextV1("en","error.originSection",values)+"\n"+fleetTextV1("de","error.originSection",values));}
 const workerOrigin=parsed.section==="workers"?parsed.origin:undefined;
 const context={root,environment,language,now,origin:parsed.origin,workerOrigin},read=ports.readers??FLEET_READERS_V1;
 const began=performance.now(),timeout=schema.definitions.Policy.const.readers.timeoutMilliseconds;
 let facts=await collectFleetFactsV1(context,read,undefined,(workerOrigin===undefined?readers:sectionReaders) as readonly FleetSourceV1["id"][]|undefined,!parsed.detail&&parsed.origin===undefined&&parsed.section===undefined);
 if(workerOrigin!==undefined&&!facts.workers?.rows.some(row=>row.origin===workerOrigin)){
  const lookup=schema.definitions.Policy.const.summary.originReaders.filter(id=>!sectionReaders!.includes(id)) as readonly FleetSourceV1["id"][];
  const other=await collectFleetFactsV1(context,read,Math.max(1,timeout-(performance.now()-began)),lookup);
  facts={...facts,...other,sources:[...facts.sources,...other.sources]};
 }
 const report=summarizeFleetV1(facts,language),problems=validateFleetReportV1(report);
 if(problems.length>0)throw Error(fleetTextV1(language,"error.invalid",{details:problems.slice(0,3).join("; ")}));
 if(!parsed.detail&&parsed.origin===undefined&&parsed.section===undefined){
  const summary=summarizeFleetReportV1(report,parsed.limit),invalid=validateFleetSummaryV1(summary);
  if(invalid.length>0)throw Error(fleetTextV1(language,"error.invalid",{details:invalid.slice(0,3).join("; ")}));
  if(parsed.json)write(renderFleetJsonV1(summary));
  else{
   for(const line of formatFleetSummaryV1(language,summary))write(line);
   const {readHostsSummaryLineV1}=await import("../🖥️hosts/📇️summary/🟦️.ts"),machines=await readHostsSummaryLineV1(root,environment,language,now());
   if(machines!==undefined)write(machines);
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
