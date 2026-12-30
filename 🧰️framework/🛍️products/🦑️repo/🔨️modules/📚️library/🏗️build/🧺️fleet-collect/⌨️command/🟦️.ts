import{resolveLanguageV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{storeGateV1}from"../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import{FLEET_COLLECT_POLICY_V1 as P,FLEET_COLLECT_CLASSES_V1,fleetCollectPreviewScopeV1,createFleetCollectRequestV1,fleetCollectBothV1,fleetCollectFilesV1,fleetCollectStateV1,fleetCollectTextV1,readFleetCollectRequestV1,readFleetCollectResultV1,readFleetCollectPickupOwnersV1,readFleetCollectWithdrawalV1,withdrawFleetCollectDryRunV1,waitFleetCollectV1,writeFleetCollectRequestV1,type FleetCollectIoV1,type FleetCollectLanguageV1,type FleetCollectRowV1,type FleetCollectSigningV1}from"../🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🧷️ The closed arguments of `repo fleet collect`: a request for named workers or all of them, or `status <id>`. */
export type FleetCollectArgumentsV1=Readonly<{kind:"status";id:string;json:boolean}>|Readonly<{kind:"cancel";id:string;resultSha256:string;json:boolean}>|Readonly<{kind:"request";targets:readonly string[];all:boolean;classes:readonly string[];dryRun:boolean;wait:boolean;waitSeconds:number;json:boolean}>;

/** 🧷️ Reads `collect [<worker>...|--all] [--what=<class>[,<class>]...] [--dry-run] [--no-wait] [--wait=<seconds>] [--json]` and `collect status <id> [--json]`; the global `--language` is consumed here; every unknown, repeated or contradicting option is refused in both languages. Without `--what` every class of the closed set is asked.
 * @see ./🧪️tests/🟦️.ts */
export function fleetCollectArgumentsV1(args:readonly string[]):FleetCollectArgumentsV1{
 const syntax=():never=>{throw Error(fleetCollectBothV1("error.syntax"));},rest=args.slice(1);
 for(let at=0;at<rest.length;at++)if(rest[at]==="--language")rest.splice(at,2);else if(rest[at]!.startsWith("--language="))rest.splice(at--,1);
 const json=rest.includes("--json"),words=rest.filter(word=>!word.startsWith("--")),flags=rest.filter(word=>word.startsWith("--")&&word!=="--json");
 if(rest.filter(word=>word==="--json").length>1)syntax();
 if(words[0]==="cancel"){if(words.length!==3||flags.length>0||!new RegExp(`^[a-z0-9]{${P.idLength}}$`,"u").test(words[1]!)||!/^[a-f0-9]{64}$/u.test(words[2]!))syntax();return{kind:"cancel",id:words[1]!,resultSha256:words[2]!,json};}
 if(words[0]==="status"){if(words.length!==2||flags.length>0||!new RegExp(`^[a-z0-9]{${P.idLength}}$`,"u").test(words[1]!))syntax();return{kind:"status",id:words[1]!,json};}
 let all=false,dryRun=false,wait=true,waitSeconds:number=P.waitSeconds;const classes:string[]=[],seen=new Set<string>();
 for(const flag of flags){
  const name=flag.split("=")[0]!;
  if(name!=="--what"&&seen.has(name))syntax();
  seen.add(name);
  if(flag==="--all")all=true;else if(flag==="--dry-run")dryRun=true;else if(flag==="--no-wait")wait=false;
  else if(name==="--what"&&flag.includes("=")){for(const item of flag.slice(7).split(",")){if(item==="")syntax();if(!(FLEET_COLLECT_CLASSES_V1 as readonly string[]).includes(item))throw Error(fleetCollectBothV1("error.class",{class:item,list:FLEET_COLLECT_CLASSES_V1.join(", ")}));if(!classes.includes(item))classes.push(item);}}
  else if(name==="--wait"&&flag.includes("=")){const value=Number(flag.slice(7));if(!Number.isSafeInteger(value)||value<1||value>P.maximumWaitSeconds)throw Error(fleetCollectBothV1("error.wait",{maximum:P.maximumWaitSeconds}));waitSeconds=value;}
  else syntax();
 }
 if(classes.includes(P.unreferencedPreviewClass)&&(!fleetCollectPreviewScopeV1(classes,dryRun)||all||words.length!==1))throw Error(fleetCollectBothV1("error.unreferenced-preview"));
 if(!wait&&seen.has("--wait"))syntax();
 if(words.length===0&&!all||words.length>0&&all)throw Error(fleetCollectBothV1("error.target"));
 if(words.length>P.maximumTargets||words.some(word=>!/^[a-z][a-z0-9-]{0,63}$/u.test(word)))syntax();
 return{kind:"request",targets:[...new Set(words)],all,classes:classes.length===0?[...P.classes]:classes,dryRun,wait,waitSeconds,json};
}

const reasonText=(language:FleetCollectLanguageV1,code:string):string=>{try{return fleetCollectTextV1(language,`reason.${code}`);}catch{return code;}};

/** 🖨️ The text lines of one answer in one language: the state, then per class what it freed or would free, what it kept and why (grouped, then every kept item with its size and reason, the listed ones; the rest is counted), the removed items, a typed refusal and the total. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function fleetCollectLinesV1(language:FleetCollectLanguageV1,row:FleetCollectRowV1):readonly string[]{
 const say=(key:string,values:Record<string,string|number>={})=>fleetCollectTextV1(language,key,values),state=say(`state.${row.state}`),result=row.result,lines:string[]=[];
 if(row.state==="running"&&result!==undefined)return[say("line.state",{target:row.target,state,detail:say("line.running",{done:result.progress.done,total:result.progress.total,current:result.progress.current??"-"})})];
 if(result===undefined||row.state==="requested"||row.state==="picked-up"||row.state==="expired")return[say("line.state",{target:row.target,state,detail:""})];
 if(result.refusal!==undefined&&result.classes.length===0)return[say("line.refusal",{target:row.target,reason:result.refusal[language]})];
 for(const entry of result.classes){
  lines.push(say("line.class",{target:row.target,class:entry.class,outcome:say(`outcome.${entry.state}`),bytes:formatDiskBytesV1(entry.bytes)}));
  if(entry.unreferencedPreview!==undefined)lines.push(say("line.unreferenced-preview",{objects:entry.unreferencedPreview.objects,bytes:formatDiskBytesV1(entry.unreferencedPreview.bytes)}));
  for(const kept of entry.kept)lines.push("  "+say("line.kept",{target:row.target,count:kept.count,reason:reasonText(language,kept.reason),bytes:formatDiskBytesV1(kept.bytes)}));
  for(const item of entry.keptItems??[])lines.push("  "+(["cut-estimate","cut-upper-bound","cut-measured"].includes(item.reason)?say("item.fact",{path:item.path,reason:reasonText(language,item.reason)}):item.reason==="host-free-measured"?say("item.host-free",{path:item.path}):say("item.kept",{path:item.path,bytes:formatDiskBytesV1(item.bytes),reason:reasonText(language,item.reason)})+(item.ageHours===undefined?"":say("item.age",{hours:item.ageHours}))));
  const unlisted=entry.kept.reduce((sum,kept)=>sum+kept.count,0)-(entry.keptItems?.filter(item=>!["cut-estimate","cut-upper-bound","cut-measured"].includes(item.reason)).length??0);
  if(entry.keptItems!==undefined&&unlisted>0)lines.push("  "+say("item.kept-more",{count:unlisted}));
  for(const item of entry.items)lines.push("  "+say(result.dryRun?"item.would-remove":"item.remove",{path:item.path,bytes:formatDiskBytesV1(item.bytes),reason:reasonText(language,item.reason)}));
  if(entry.refusal!==undefined)lines.push("  "+say("line.refusal",{target:row.target,reason:entry.refusal[language]}));
  if(entry.casLock!==undefined)lines.push("  "+(entry.casLock.state==="observed"?say("line.cas-lock-observed",{pid:entry.casLock.pid,beatMs:entry.casLock.beatMs}):say("line.cas-lock-unknown")));
  if(entry.casLock?.state==="observed"&&entry.casLock.role!==undefined)lines.push("  "+say("line.cas-lock-role",{role:entry.casLock.role}));
 }
 lines.push(say("line.done",{target:row.target,outcome:say(row.state==="done"?result.dryRun?"outcome.dry-run":"outcome.done":`state.${row.state}`),seconds:Math.round((result.durationMs??0)/1000),bytes:formatDiskBytesV1(result.bytes??0)}));
 return lines;
}

/** 🎛️ What the command touches besides the checkout; tests replace them. */
export type FleetCollectCommandPortsV1=Readonly<{io?:FleetCollectIoV1;signing?:FleetCollectSigningV1;machine?:Readonly<{originId:string;storeRoot:string|undefined}>;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;id?:()=>string}>;


const collectionSucceededV1=(row:FleetCollectRowV1,preview=false):boolean=>{
 const result=row.result;
 if(preview&&(!result?.dryRun||result.classes.length!==1||result.classes[0]?.class!==P.unreferencedPreviewClass||result.classes[0]?.unreferencedPreview?.bytes!==result.classes[0]?.bytes))return false;
 return row.state==="done"&&result!==undefined&&result.classes.length>0&&result.classes.every(entry=>entry.state===(result.dryRun?"dry-run":"done"));
};

/** ▶️ Runs `repo fleet collect`: writes one signed request per target worker into the fleet store, then waits for the answers (bounded by `--wait`, default 600 s; Ctrl-C withdraws the requests that no worker has finished) printing every change of state and progress, or with `--no-wait` prints the request ids. `status <id>` reads one answer. Exit codes are 0 when every requested class succeeds, 1 for a failed or refused class or a refused, expired or cancelled worker, and 2 when the local wait is pending, timed out or cancelled. It takes no lease, loads no graph and runs nothing on this machine; the worker's own role does the work.
 * @see ./🧪️tests/🟦️.ts */
export async function runFleetCollectCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,ports:FleetCollectCommandPortsV1={}):Promise<number>{
 const parsed=fleetCollectArgumentsV1(args),language=resolveLanguageV1(["en","de"] as const,args,environment).language as FleetCollectLanguageV1,now=ports.now??Date.now;
 const{readFleetMachineV1}=await import("../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),machine=ports.machine??readFleetMachineV1(root),store=machine?.storeRoot??environment.SEMIO_FLEET_STORE_ROOT;
 if(machine===undefined||ports.io===undefined&&(store===undefined||store===""))throw Error(fleetCollectBothV1("error.store"));
 if(ports.io===undefined){await storeGateV1.settle(store);const skipped=storeGateV1.skip(store);if(skipped!==undefined)throw Error(`${skipped.en} / ${skipped.de}`);}
 const io=ports.io??fleetCollectFilesV1(store!),signing=ports.signing??(await import("../🔌️real/🟦️.ts")).realFleetCollectSigningV1(root,store!),requester=machine.originId;
 if(parsed.kind==="cancel"){const receipt=await withdrawFleetCollectDryRunV1({io,signing,requester,id:parsed.id,resultSha256:parsed.resultSha256,now});write(parsed.json?JSON.stringify(receipt,null,2):language==="de"?`Rücknahme für ${parsed.id} angefordert; ein signiertes Worker-Endergebnis steht noch aus.`:`Withdrawal requested for ${parsed.id}; a signed worker terminal result is still pending.`);return 0;}
 if(parsed.kind==="status"){
  const withdrawal=await readFleetCollectWithdrawalV1(io,signing,requester,parsed.id),liveRequest=readFleetCollectRequestV1(io,requester,parsed.id),request=liveRequest??withdrawal?.request.request;
  if(request===undefined)throw Error(fleetCollectBothV1("error.unknown-id",{id:parsed.id}));
  const result=await readFleetCollectResultV1(io,signing,request),row:FleetCollectRowV1={target:request.target,id:request.id,state:fleetCollectStateV1({expiresAtMs:request.expiresAtMs,nowMs:now(),...result===undefined?{}:{result}}),...result===undefined?{}:{result}};
  const ownerObservation=await readFleetCollectPickupOwnersV1(io,signing,request);
  if(parsed.json)write(JSON.stringify({...row,ownerObservation,...withdrawal===undefined?{}:{withdrawal:withdrawal.withdrawal,withdrawalDisposition:liveRequest===undefined?"withdrawn":"intent"}},null,2));
  else{write(fleetCollectTextV1(language,"line.status",{id:row.id,target:row.target,requester,state:fleetCollectTextV1(language,`state.${row.state}`)}));if(withdrawal!==undefined)write(liveRequest!==undefined?(language==="de"?"Signierte Rücknahmeabsicht gespeichert; die Anfrage ist noch vorhanden.":"Signed withdrawal intent recorded; the request is still present."):(language==="de"?"Anfrage zurückgezogen; nur ein signiertes Worker-Endergebnis bestätigt den Abschluss.":"Request withdrawn; only a signed worker terminal confirms completion."));for(const line of fleetCollectLinesV1(language,row))write(line);}
  return collectionSucceededV1(row,request.classes.includes(P.unreferencedPreviewClass))?0:row.state==="requested"||row.state==="picked-up"||row.state==="running"?2:1;
 }
 const workers=io.origins().filter(origin=>origin!==requester&&!origin.endsWith("-server")&&io.files(origin).includes("ready.json")),targets=parsed.all?workers:parsed.targets;
 if(targets.length===0)throw Error(fleetCollectBothV1("error.no-workers"));
 for(const target of targets)if(!io.origins().includes(target))throw Error(fleetCollectBothV1("error.unknown-worker",{target}));
 const sent=targets.map(target=>writeFleetCollectRequestV1(io,signing,createFleetCollectRequestV1({requester,target,classes:parsed.classes,dryRun:parsed.dryRun,nowMs:now(),...ports.id===undefined?{}:{id:ports.id()}}),now()));
 if(!parsed.json)for(const request of sent)write(fleetCollectTextV1(language,"line.requested",{target:request.target,classes:request.classes.join(", "),dry:request.dryRun?fleetCollectTextV1(language,"line.dry"):"",id:request.id,minutes:Math.round((request.expiresAtMs-request.createdAtMs)/60000)}));
 if(!parsed.wait){
  if(parsed.json)write(JSON.stringify({requests:sent.map(request=>({target:request.target,id:request.id,expiresAtMs:request.expiresAtMs}))},null,2));
  else for(const request of sent)write(fleetCollectTextV1(language,"line.no-wait",{id:request.id,target:request.target}));
  return 0;
 }
 const controller=new AbortController(),interrupt=():void=>controller.abort();ports.signal?.addEventListener("abort",interrupt,{once:true});process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 try{
  const waited=await waitFleetCollectV1({io,signing,requester,targets:sent.map(request=>({origin:request.target,id:request.id,expiresAtMs:request.expiresAtMs})),waitSeconds:parsed.waitSeconds,now,sleep:ports.sleep??sleepUnlessAborted,signal:controller.signal,...parsed.json?{}:{onUpdate:row=>{for(const line of fleetCollectLinesV1(language,row))write(line);}}});
  if(parsed.json)write(JSON.stringify({outcome:waited.outcome,requests:waited.rows},null,2));
  else if(waited.outcome==="timeout")write(fleetCollectTextV1(language,"line.timeout",{seconds:parsed.waitSeconds,ids:waited.rows.filter(row=>row.state==="requested"||row.state==="picked-up"||row.state==="running").map(row=>row.id).join(", ")}));
  else if(waited.outcome==="cancelled")write(fleetCollectTextV1(language,"line.cancelled",{count:waited.rows.filter(row=>!["done","refused","expired","cancelled"].includes(row.state)).length}));
  return waited.outcome==="finished"?waited.rows.every(row=>collectionSucceededV1(row,parsed.classes.includes(P.unreferencedPreviewClass)))?0:1:2;
 }finally{process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);}
}

