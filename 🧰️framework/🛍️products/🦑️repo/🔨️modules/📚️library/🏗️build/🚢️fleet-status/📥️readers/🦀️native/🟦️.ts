import {isAbsolute} from "node:path";
import type {FleetHeadV1} from "../../../../../🤝️shared-worktree/📒️journal/🟦️.ts";
import {observeProcessLinesV1} from "../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🔌️ Selects the fleet reader bound by the launcher to the running repo executable. */
export function launcherFleetReaderV1(environment:Readonly<Record<string,string|undefined>>):string|undefined{
 const reader=environment.SEMIO_FLEET_NATIVE_READER;
 return reader!==undefined&&isAbsolute(reader)&&reader===environment.SEMIO_TOOL_REPO?reader:undefined;
}

export type FleetHeadReadingV1=Readonly<{type:"heads";heads:Readonly<Record<string,FleetHeadV1>>}|{type:"declined"}>;

type Request=Readonly<{executable:string;store:string;nowMs:number;signal?:AbortSignal;validate?:(message:unknown)=>boolean}>&({section:"replica-lag";attestations?:boolean;workspace?:string}|{section:"rates"|"backlog";workspace?:string}|{section:"workers";origin?:string;onlyOrigin?:string;details?:boolean;input?:AsyncIterable<Uint8Array>}|{section:"memory";origin?:string;local?:string}|{section:"sealed"|"replica-tail"|"replica-views"|"replica-gaps"|"worker-report";input:string}|{section:"key-samples";input:AsyncIterable<Uint8Array>}|{section:"replica-cut"});

/** 🔌️ Receives observations from the launcher-bound fleet task and ends the child on cancellation. */
export async function readNativeFleetV1<Message extends {type:string}>(input:Request,observe:(message:Message)=>void):Promise<boolean>{
 if(input.signal?.aborted||!isAbsolute(input.executable))return false;
 let complete=false;
 const options=input.section==="workers"?[...input.input===undefined?[]:["--published-heads"],...input.details?["--details"]:[],...input.onlyOrigin!==undefined?["--origin-only",input.onlyOrigin]:input.origin===undefined?[]:[input.origin]]:input.section==="memory"?[input.origin??"",input.local??""]:input.section==="replica-lag"?[...input.attestations===true?["--attestations"]:[],...input.workspace===undefined?[]:["--witness"]]:[];
 const code=await observeProcessLinesV1(input.executable,["--read-fleet",input.section,input.store,String(input.nowMs),...options],input.signal,line=>{
   const message=JSON.parse(line) as Message&{complete?:boolean};
   if(input.validate!==undefined&&!input.validate(message))throw refuseBuildV1("invalid","fleet-status.invalid-native-fleet-observation");
   if(message.type==="complete")complete=message.complete===true;
   else observe(message);
 },"input" in input?input.input:(input.section==="backlog"||input.section==="rates"||input.section==="replica-lag")?input.workspace:undefined);
 return code===0&&complete;
}
