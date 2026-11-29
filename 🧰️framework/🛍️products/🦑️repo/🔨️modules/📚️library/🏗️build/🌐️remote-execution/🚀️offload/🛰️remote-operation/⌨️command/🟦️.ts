import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {resolveLanguageV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {createRemoteAdoptPortV1} from "../🧲️adopt/🟦️.ts";
import {runRemoteOperationV1,type RemoteOperationPortsV1} from "../🔌️client/🟦️.ts";
import {cleanRemoteRootsV1} from "../🧼️clean/🟦️.ts";
import {remoteProgressLineV1,remoteOperationBothV1,remoteOperationTextV1,remoteOperationTableV1,type RemoteArgumentValueV1,type RemoteTargetV1} from "../📐️policy/🟦️.ts";
import {openRemoteRunningV1,remoteRunningDirectoryV1} from "../📋️registry/🟦️.ts";

/** 🧷️ The parsed form of `repo fleet run`: the operation id, the target, the typed arguments and the budget overrides. */
export type RemoteRunArgumentsV1=Readonly<{id:string;target:RemoteTargetV1;arguments:Readonly<Record<string,RemoteArgumentValueV1>>;seconds?:number;memoryMegabytes?:number}>;

/** 🧷️ Reads `run --on <worker|any> [--capability <name>] [--headroom <MB>] [--memory <MB>] [--seconds <n>] <operation> [<word>...] [--<flag>[=<value>]]...` against the catalogue: the longest leading words that name an operation are its id, every `--flag` must be declared by that operation, bare words fill its one positional argument; nothing else is accepted (the validation proper is `resolveRemoteOperationV1`). */
export function remoteRunArgumentsV1(args:readonly string[],table:ReturnType<typeof remoteOperationTableV1>=remoteOperationTableV1()):RemoteRunArgumentsV1{
 const syntax=():never=>{throw Error(remoteOperationBothV1("error.syntax"));},rest:string[]=[];
 let on:string|undefined,capability:string|undefined,headroom:number|undefined,memory:number|undefined,seconds:number|undefined;
 const number=(text:string|undefined):number=>{const value=Number(text);return Number.isSafeInteger(value)&&value>0?value:syntax();};
 for(let at=1;at<args.length;at++){
  const argument=args[at]!,[name,inline]=argument.startsWith("--")?[argument.split("=")[0]!,argument.includes("=")?argument.slice(argument.indexOf("=")+1):undefined]:[argument,undefined];
  if(name==="--lang"){if(inline===undefined)at++;continue;}
  const value=():string|undefined=>inline??args[++at];
  if(name==="--on")on=value();else if(name==="--capability")capability=value();else if(name==="--headroom")headroom=number(value());else if(name==="--memory")memory=number(value());else if(name==="--seconds")seconds=number(value());else rest.push(argument);
 }
 if(on===undefined||on==="")throw Error(remoteOperationBothV1("error.target"));
 const words:string[]=[];let index=0;
 while(index<rest.length&&!rest[index]!.startsWith("--")&&words.length<2)words.push(rest[index++]!);
 const id=words.length===2&&table.has(words.join(" "))?words.join(" "):words.length>=1&&table.has(words[0]!)?words[0]!:"";
 if(id==="")syntax();
 const row=table.get(id)!,taken=id.split(" ").length,positional=[...words.slice(taken),...rest.slice(index).filter(item=>!item.startsWith("--"))],values:Record<string,RemoteArgumentValueV1>={};
 for(const item of rest.slice(index).filter(entry=>entry.startsWith("--"))){
  const [flag,...more]=item.split("="),spec=row.spec.arguments.find(entry=>entry.flag===flag);
  if(spec===undefined)syntax();
  values[spec!.name]=spec!.kind==="flag"?true:more.length===0?syntax():more.join("=");
 }
 const list=row.spec.arguments.find(entry=>entry.kind==="words"||entry.kind==="paths"||entry.kind==="names");
 if(positional.length>0){if(list===undefined)syntax();values[list!.name]=positional;}
 return Object.freeze({id,target:on==="any"?{kind:"any" as const,capability:capability??row.spec.capability,headroomMegabytes:headroom??row.spec.memoryMegabytes}:{kind:"worker" as const,name:on},arguments:values,...seconds===undefined?{}:{seconds},...memory===undefined?{}:{memoryMegabytes:memory}});
}

/** 🎛️ What `repo fleet run` touches besides the checkout; tests replace them. */
export type RemoteRunCommandPortsV1=Readonly<{ports?:RemoteOperationPortsV1;now?:()=>number;signal?:AbortSignal;registry?:string}>;

/** ▶️ Runs `repo fleet run`: ships the operation to the worker (progress with rate and eta on stderr-style lines through `write`, Ctrl-C cancels the worker's whole process tree), records itself for `repo fleet status` while it runs, prints the worker's structured result or the typed bilingual fault, adopts a sealed generation by digest. Exit codes: 0 done, 1 the operation failed on the worker, 2 refused, cancelled or no worker. */
export async function runFleetRunCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,own:RemoteRunCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de",parsed=remoteRunArgumentsV1(args),row=remoteOperationTableV1().get(parsed.id)!,controller=new AbortController(),interrupt=():void=>controller.abort();
 own.signal?.addEventListener("abort",interrupt,{once:true});process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 const registry=openRemoteRunningV1({directory:own.registry??remoteRunningDirectoryV1(root),nonce:[...crypto.getRandomValues(new Uint8Array(16))].map(byte=>byte.toString(16).padStart(2,"0")).join(""),operation:parsed.id,worker:parsed.target.kind==="worker"?parsed.target.name:"any",...own.now===undefined?{}:{now:own.now}});
 try{
  const adopt=row.spec.adopts===undefined?undefined:await createRemoteAdoptPortV1(root,environment),ports:RemoteOperationPortsV1={...own.ports,...own.ports?.adopt===undefined&&adopt!==undefined?{adopt}:{}};
  const outcome=await runRemoteOperationV1({root,memoRoot:mkdtempSync(join(tmpdir(),"semio-remote-run-")),environment,id:parsed.id,arguments:parsed.arguments,target:parsed.target,budget:{seconds:parsed.seconds??row.spec.seconds,memoryMegabytes:parsed.memoryMegabytes??row.spec.memoryMegabytes},language,signal:controller.signal,ports,
   onAccepted:worker=>{registry.worker(worker);write(remoteOperationTextV1(language,"line.accepted",{operation:parsed.id,worker}));},
   onProgress:(progress,worker)=>{registry.progress(progress);write(remoteProgressLineV1(language,parsed.id,worker,progress));}});
  if(outcome.kind==="fault"){write(outcome.fault[language]);return outcome.fault.code==="failed"?1:2;}
  write(remoteOperationTextV1(language,"line.done",{operation:parsed.id,worker:outcome.worker,seconds:outcome.seconds}));
  if(outcome.adopted!==undefined)write(remoteOperationTextV1(language,"line.adopted",{generation:outcome.adopted.generation,owners:outcome.result.adoption?.owners??0,worker:outcome.worker,digest:outcome.adopted.digest.slice(0,12)}));
  if(outcome.result.result!==undefined)write(JSON.stringify(outcome.result.result));else if(outcome.result.tail.stdout!=="")write(outcome.result.tail.stdout);
  return 0;
 }finally{registry.end();process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);}
}

/** 🧼️ Runs `repo fleet clean <name>...`: the store-safe removal of named overlay and clone folders of this machine (`cleanRemoteRootsV1`), the operation `fleet clean` the fleet runs remotely. */
export async function runFleetCleanCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de",names=args.slice(1).filter((item,at,all)=>item!=="--lang"&&!item.startsWith("--lang=")&&all[at-1]!=="--lang");
 if(names.length===0||names.some(name=>name.startsWith("--")))throw Error(remoteOperationBothV1("error.syntax"));
 const [{landOverlayBaseV1,readLandPolicyV1},{readFleetMachineV1}]=await Promise.all([import("../../../../🚉️land/🟦️.ts"),import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts")]),base=landOverlayBaseV1(root,environment,readLandPolicyV1()),machine=readFleetMachineV1(root);
 const done=cleanRemoteRootsV1({base,checkout:root,stores:machine?.storeRoot===undefined?[]:[machine.storeRoot],names});
 if(done.removed.length>0)write(remoteOperationTextV1(language,"line.cleaned",{count:done.removed.length,base,names:done.removed.join(", ")}));
 for(const item of done.kept)write(remoteOperationTextV1(language,"line.kept",{name:item.name,reason:item.reason==="absent"?remoteOperationTextV1(language,"reason.absent"):remoteOperationTextV1(language,"reason.protected")}));
 return 0;
}
