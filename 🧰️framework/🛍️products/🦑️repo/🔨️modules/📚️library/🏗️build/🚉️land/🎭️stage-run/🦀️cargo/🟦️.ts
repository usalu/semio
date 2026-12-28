import {spawn} from "node:child_process";
import {existsSync,lstatSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import {CARGO_LAND_OVERLAY_VARIABLE_V1} from "../../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {rustDoorV1} from "../../../🦀️rust-change/🚦️gate/🟦️.ts";
import {machineStateDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {stageOmittedHintsV1,withPatchOverlayV1,withStageOverlayV1,type StageRunPortsV1,type StageRunRequestV1,type StageRunResultV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {refuseStageRunV1,stageRunTextV1} from "../📖️texts/🟦️.ts";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 🧿️ The declared Cargo ingress of the stage overlay (`../🧬️schema/🔣️.json`, definition `Cargo`): the Repo verb, stores and configurations of `repo cargo` and the defaults. */
export const STAGE_CARGO_PROTOCOL_V1=Object.freeze({...schema.definitions.Cargo.const});
/** 🪆️ One Cargo ingress call in the overlay: the arguments after `--`, the store and configuration of `repo cargo`, the overlay folder it runs in, the environment, a cancellation signal and a receiver of the output lines as they come. */
export type StageCargoRunV1=Readonly<{root:string;overlay:string;arguments:readonly string[];store:string;configuration:string;environment:NodeJS.ProcessEnv;requireLiveDoor?:boolean;signal?:AbortSignal;line?:(line:string)=>void}>;
/** 🏁️ How one Cargo ingress call ended: its exit status (`null` when a signal ended it), the signal and everything it wrote to standard output and error. */
export type StageCargoOutcomeV1=Readonly<{status:number|null;output:string;truncated?:boolean;signal?:string|null}>;
/** 🔌️ The seams of the Cargo operations of a stage; tests run plain `cargo` instead of the `repo cargo` ingress. */
export type StageCargoPortsV1=StageRunPortsV1&Readonly<{cargo?:(run:StageCargoRunV1)=>Promise<StageCargoOutcomeV1>}>;
/** 🎛️ The Cargo selection of a request: the store and configuration of `repo cargo`. */
export type StageCargoRequestV1=StageRunRequestV1&Readonly<{store?:string;configuration?:string}>;

/** 🧭️ Points the Cargo arguments at the overlay: a relative `--manifest-path` is read from the overlay, and without one the root manifest of the overlay is named, before a `--` of the Cargo arguments, so the live door (whose own root holds other sources) compiles the overlay. */
export function stageCargoArgumentsV1(run:Pick<StageCargoRunV1,"overlay"|"arguments">):readonly string[]{
 const flag="--manifest-path",args=[...run.arguments],at=args.findIndex(argument=>argument===flag||argument.startsWith(flag+"="));
 if(at<0){const end=args.indexOf("--");args.splice(end<0?args.length:end,0,flag,join(run.overlay,"Cargo.toml"));return args;}
 const inline=args[at]!.startsWith(flag+"="),value=inline?args[at]!.slice(flag.length+1):args[at+1]!;
 const absolute=isAbsolute(value)?value:join(run.overlay,value);
 if(inline)args[at]=flag+"="+absolute;else args[at+1]=absolute;
 return args;
}

/** 🩹️ The Cargo arguments of a patch stage: the one `--manifest-path` (before any `--`) must be a relative path of plain segments below `root` without links, and is made absolute below `root`; a second or a trailing one, an absolute or escaping path are refused. Without a manifest the arguments stay as they are.
 * @see ../🩹️patch/🟦️.ts the patch stage that runs these arguments */
export function patchCargoArgumentsV1(root:string,args:readonly string[]):readonly string[]{
 const flag="--manifest-path",end=args.indexOf("--"),head=end<0?args.length:end,hits=args.flatMap((argument,at)=>argument===flag||argument.startsWith(flag+"=")?[at]:[]);
 if(!hits.length)return args;
 if(hits.length>1||hits[0]!>=head)throw Error("one manifest before -- required");
 const at=hits[0]!,inline=args[at]!.startsWith(flag+"="),value=inline?args[at]!.slice(flag.length+1):args[at+1];
 if(value===undefined||isAbsolute(value)||/[\\:]/u.test(value)||value.split("/").some(part=>!part||part==="."||part===".."))throw Error("relative manifest path required");
 let current=root;for(const part of value.split("/")){current=join(current,part);if(lstatSync(current).isSymbolicLink())throw Error("manifest links refused");}
 const copy=[...args];if(inline)copy[at]=flag+"="+current;else copy[at+1]=current;
 return copy;
}

/** 🧾️ The environment without the run of the stage itself, so the inner `repo cargo` opens a run of its own and keeps its own log in the central runs folder like any other run, instead of joining the log of the wrapper (which only records what the wrapper process writes). */
export const stageCargoOwnRunV1=(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv=>Object.fromEntries(Object.entries(environment).filter(([name])=>!(STAGE_CARGO_PROTOCOL_V1.runVariables as readonly string[]).includes(name)));

/** 🚪️ How the Cargo ingress is started: from the live door of the checkout, the way the Rust gate of `repo land check` starts it, so the nested `repo cargo` answers to the original Repo build caller issued for the checkout root; only a checkout without a sealed implementation boots the tool cold inside the overlay. */
export function stageCargoSpawnV1(run:StageCargoRunV1,binary:string=process.env.SEMIO_REPO_BINARY??"repo"):Readonly<{command:string;arguments:readonly string[];cwd:string;environment:NodeJS.ProcessEnv}>{
 const door=rustDoorV1({root:run.root,overlay:run.overlay},run.environment),head=[STAGE_CARGO_PROTOCOL_V1.repoVerb,"--store="+run.store,"--configuration="+run.configuration,"--"];
 if(run.requireLiveDoor&&door.kind!=="live")throw Error("patch live door changed");
 if(door.kind==="overlay")return {command:binary,arguments:[...head,...run.arguments],cwd:run.overlay,environment:stageCargoOwnRunV1(run.environment)};
 return {command:binary,arguments:[...head,...stageCargoArgumentsV1(run)],cwd:door.cwd,environment:{...stageCargoOwnRunV1(run.environment),[CARGO_LAND_OVERLAY_VARIABLE_V1]:run.overlay,SEMIO_WORKSPACE_ROOT:door.root,SEMIO_MACHINE_STATE_DIRECTORY:machineStateDirectoryV1()??machinePathV1(run.root,".cache")}};
}

/** 🧺️ The bounded capture of one Cargo ingress call: every complete line, and every fragment of a human line longer than `maximumLineBytes`, is streamed to `line` as it is decoded (each stream has its own UTF-8 decoder, so a scalar split across chunks is whole); what is kept is the first run reference line plus the last `maximumTailBytes` of the lines that are no progress noise, so multi-megabyte progress never displaces the diagnostics. A JSON message stream is streamed whole; the commands outside `boundedCommands` (`metadata`, `run`, ...) keep their exact complete output. `truncated` tells that the kept output is not the complete one. */
export type StageCargoCaptureV1=Readonly<{feed:(stream:"stdout"|"stderr",chunk:Uint8Array)=>void;finish:()=>Readonly<{output:string;truncated:boolean}>}>;

type StageCargoSideV1={decoder:TextDecoder;pending:string;bytes:number;whole:string;open:boolean;noise:boolean};

/** 🪣️ Creates the capture of {@link StageCargoCaptureV1} for the Cargo arguments of one call.
 * @see ../🧬️schema/🔣️.json definition `Cargo` (`maximumTailBytes`, `maximumLineBytes`, `boundedCommands`, `messageFormat`) */
export function createStageCargoCaptureV1(args:readonly string[],line:(line:string)=>void=()=>{}):StageCargoCaptureV1{
 const rule=STAGE_CARGO_PROTOCOL_V1,command=args.find(argument=>!/^[-+]/u.test(argument)),bounded=(rule.boundedCommands as readonly string[]).includes(command??""),json=args.some(argument=>new RegExp(rule.messageFormat,"u").test(argument));
 const noise=rule.noise.map(pattern=>new RegExp(pattern,"u")),reference=new RegExp(rule.runLine,"u"),parts:string[]=[],tail:{text:string;bytes:number}[]=[],whole=bounded&&!json;
 let pinned:string|undefined,tailBytes=0,head=0,truncated=false;
 const side=():StageCargoSideV1=>({decoder:new TextDecoder(),pending:"",bytes:0,whole:"",open:false,noise:false}),sides={stdout:side(),stderr:side()};
 const retain=(at:StageCargoSideV1,text:string,end:boolean):void=>{
  const starts=!at.open;at.open=!end;if(starts)at.noise=noise.some(pattern=>pattern.test(text));
  if(at.noise){truncated=true;return;}
  if(starts&&end&&pinned===undefined&&reference.test(text)){pinned=text+"\n";return;}
  const entry={text:end?text+"\n":text,bytes:Buffer.byteLength(text)+(end?1:0)};tail.push(entry);tailBytes+=entry.bytes;
  while(tailBytes>rule.maximumTailBytes){tailBytes-=tail[head++]!.bytes;truncated=true;}
  if(head>1024){tail.splice(0,head);head=0;}
 };
 const emit=(at:StageCargoSideV1,text:string,end:boolean,say:boolean):void=>{retain(at,text,end);if(whole&&say)line(text);};
 const absorb=(at:StageCargoSideV1,piece:string):void=>{
  if(!whole)at.whole+=piece;
  if(!bounded)return;
  const text=at.pending+piece;let bytes=at.bytes+Buffer.byteLength(piece),from=0;
  while(bytes>=rule.maximumLineBytes){
   let size=0,to=from;
   while(size<rule.maximumLineBytes){const code=text.codePointAt(to)!;size+=code<0x80?1:code<0x800?2:code<0x10000?3:4;to+=code>0xffff?2:1;}
   emit(at,text.slice(from,to),false,true);bytes-=size;from=to;
  }
  at.pending=text.slice(from);at.bytes=bytes;
 };
 const close=(at:StageCargoSideV1):void=>{
  if(bounded){emit(at,at.pending,true,at.pending!==""||!at.open);at.pending="";at.bytes=0;}
  if(!whole){const complete=at.whole;at.whole="";line(complete);if(!bounded)parts.push(complete+"\n");}
 };
 const take=(at:StageCargoSideV1,text:string):void=>{
  for(let from=0;;){
   const end=text.indexOf("\n",from);
   absorb(at,end<0?text.slice(from):text.slice(from,end));
   if(end<0)return;
   close(at);from=end+1;
  }
 };
 return {
  feed:(stream,chunk)=>{const at=sides[stream];take(at,at.decoder.decode(chunk,{stream:true}));},
  finish:()=>{
   for(const at of Object.values(sides)){
    take(at,at.decoder.decode());
    if(bounded&&at.pending!==""){emit(at,at.pending,false,true);at.pending="";at.bytes=0;at.open=false;}
    if(!whole&&at.whole!==""){line(at.whole);if(!bounded)parts.push(at.whole);at.whole="";}
   }
   return {output:bounded?(pinned??"")+tail.slice(head).map(entry=>entry.text).join(""):parts.join(""),truncated};
  }
 };
}

/** 🩻️ The failure lines of an inner Cargo call: what it ended with (exit status or signal) and the location of its own run log first, then the last lines of its output without the progress and heartbeat lines (`noise` of the protocol), so a compiler diagnostic or a build-entry or tool failure is the tail instead of a wait line. */
export function stageCargoFailureLinesV1(outcome:StageCargoOutcomeV1,language:"en"|"de"):readonly string[]{
 const rule=STAGE_CARGO_PROTOCOL_V1,noise=rule.noise.map(pattern=>new RegExp(pattern,"u")),reference=new RegExp(rule.runLine,"u"),all=outcome.output.split("\n").filter(Boolean);
 const found=all.map(line=>reference.exec(line)).find(match=>match!==null),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(language,key,values);
 const diagnostics=all.filter(line=>!reference.test(line)&&!noise.some(pattern=>pattern.test(line)));
 return [
  outcome.signal?text("cargo.signal",{signal:outcome.signal}):text("cargo.status",{status:outcome.status??"-"}),
  ...found?[text("cargo.run",{id:found[1]!,path:found[2]!})]:[],
  ...diagnostics.length?[]:[text("cargo.silent")],
  ...diagnostics.slice(-rule.tailLines),
  ...outcome.truncated?[text("cargo.truncated")]:[]
 ];
}

/** 🫐️ Runs one Cargo command through `repo cargo` (the Cargo ingress, tool registry, capacity gate, progress and cancellation) from the door chosen by {@link stageCargoSpawnV1}, over the sources of the overlay; the output lines are forwarded as they arrive. Never touches the stage or the live tree itself. */
export const stageCargoIngressV1:NonNullable<StageCargoPortsV1["cargo"]>=run=>new Promise((finish,fail)=>{
 const start=stageCargoSpawnV1(run),child=spawn(start.command,[...start.arguments],{cwd:start.cwd,env:start.environment,stdio:["ignore","pipe","pipe"],windowsHide:true,...run.signal?{signal:run.signal}:{}});
 const capture=createStageCargoCaptureV1(run.arguments,run.line);let aborted:Error|undefined;
 child.stdout.on("data",(chunk:Buffer)=>capture.feed("stdout",chunk));child.stderr.on("data",(chunk:Buffer)=>capture.feed("stderr",chunk));
 child.on("error",error=>{if(run.signal?.aborted)aborted=error;else fail(error);});
 child.on("close",(status,signal)=>{const kept=capture.finish();if(aborted)fail(aborted);else finish({status,signal,...kept});});
});

/** 🪢️ The environment of a Cargo call: the process environment under the one of the request. */
export const stageCargoEnvironmentV1=(request:StageRunRequestV1):NodeJS.ProcessEnv=>({...process.env,...request.environment});

/** 🦀️ `repo stage cargo <stage> [--store=] [--configuration=] -- <cargo args>`: runs the Cargo command against the overlay of the stage (live plus stage) through the Cargo ingress, so a large carve is compiled or measured before `repo land`; the output lines are streamed as progress and the last ones are the result, the exit status of Cargo is the verdict, a cancellation ends the child. The stage and the live tree are never written (Cargo writes only into the overlay).
 * @see ../🔒️lock/🟦️.ts the lock regeneration that runs the same ingress per workspace */
export async function stageCargoV1(request:StageCargoRequestV1,ports:StageCargoPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),rule=STAGE_CARGO_PROTOCOL_V1;
 const store=request.store??rule.defaultStore,configuration=request.configuration??rule.defaultConfiguration;
 if(!request.files.length)throw refuseStageRunV1("usage","cargo.arguments");
 if(!(rule.stores as readonly string[]).includes(store))throw refuseStageRunV1("usage","cargo.store",{value:store});
 if(!(rule.configurations as readonly string[]).includes(configuration))throw refuseStageRunV1("usage","cargo.configuration",{value:configuration});
 const patched=existsSync(join(request.directory,"patch-stage.json"));
 if(patched&&existsSync(join(request.directory,"stage.json")))throw Error("ambiguous stage inputs");
 const environment=stageCargoEnvironmentV1(request);
 const run=async(overlay:string,live:boolean,args:readonly string[]):Promise<StageRunResultV1>=>{
  const answer=(status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"cargo",stage:request.directory,overlay,status,seconds:Math.round((now()-begin)/100)/10,lines});
  notice(text("progress.cargo",{arguments:request.files.join(" "),store,configuration}));
  try{
   const outcome=await (ports.cargo??stageCargoIngressV1)({root:request.root,overlay,arguments:args,store,configuration,environment,line:notice,...live?{requireLiveDoor:true}:{},...request.signal?{signal:request.signal}:{}});
   const lines=outcome.status===0?outcome.output.split("\n").filter(Boolean).slice(-rule.tailLines):stageCargoFailureLinesV1(outcome,request.language);
   return answer(outcome.status===0?"passed":"failed",[...lines,...stageOmittedHintsV1(lines,request.language)]);
  }catch(error){if(request.signal?.aborted)return answer("cancelled",[]);throw error;}
 };
 if(patched)return withPatchOverlayV1(request,ports,overlay=>rustDoorV1({root:request.root,overlay},environment).kind,(overlay,{live})=>run(overlay,live,patchCargoArgumentsV1(overlay,request.files)));
 return withStageOverlayV1(request,ports,overlay=>run(overlay,false,request.files));
}
