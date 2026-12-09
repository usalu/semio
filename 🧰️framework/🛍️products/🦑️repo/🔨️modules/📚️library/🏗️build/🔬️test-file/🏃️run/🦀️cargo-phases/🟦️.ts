import {StringDecoder} from "node:string_decoder";
import wire from "./🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🦀️ Preserves the selected Cargo test and requests Cargo's machine-readable build boundary. */
export function cargoTestArgumentsV1(args:readonly string[]):readonly string[]{
 const cargo=args.indexOf("--"),boundary=args.indexOf("--",cargo+1);
 if(args[0]!=="cargo"||cargo<1||args[cargo+1]!=="test")throw refuseBuildV1("invalid","test-file.exact-cargo-test-selection-required");
 const head=args.slice(0,boundary<0?undefined:boundary);
 if(head.includes("--no-run")||head.some(arg=>arg==="--message-format"||arg.startsWith("--message-format=")))throw refuseBuildV1("failed","test-file.cargo-test-execution-requires-its-own-message");
 return Object.freeze([...head,"--message-format=json-render-diagnostics",...(boundary<0?[]:args.slice(boundary))]);
}

/** 📈 Multiplies the Cargo preparation idle window into its absolute ceiling, so a long progressing cold build is never killed while a stalled one still is. */
export const CARGO_PREPARATION_CEILING_FACTOR_V1=wire.definitions.Port.const.preparationCeilingFactor;

function cargoBuildEventsV1(event:(value:{reason?:unknown;success?:unknown})=>void){
 const decoder=new StringDecoder("utf8"),maximum=wire.definitions.Port.const.maximumLineCharacters;
 let pending="",discard=false;
 const consume=(text:string)=>{for(const part of text.split(/(?<=\n)/u)){
  if(!discard){pending+=part;if(pending.length>maximum){pending="";discard=true;}}
  if(part.endsWith("\n")){
   if(!discard){
    let value:unknown;try{value=JSON.parse(pending.trimEnd());}catch{}
    if(value&&typeof value==="object")event(value);
   }
   pending="";discard=false;
  }
 }};
 return {write:(bytes:Uint8Array)=>consume(decoder.write(Buffer.from(bytes))),finish:()=>consume(decoder.end())};
}

/** 🏁 Publishes the exact successful Cargo boundary to a result renderer whose worker owns its deadlines. */
export function observeCargoTestStartV1(onStart:()=>void):(bytes:Uint8Array)=>void{
 let started=false;
 return cargoBuildEventsV1(({reason,success})=>{
  if(!started&&reason==="build-finished"&&success===true){started=true;onStart();}
 }).write;
}

/** ⏱️ Enforces distinct monotonic preparation and execution budgets from Cargo's exact successful build boundary; each `compiler-artifact` event renews the preparation window up to `ceilingMs`. */
export function cargoTestDeadlineV1(preparationMs:number,executionMs:number,onStart:()=>void,now:()=>number=()=>performance.now(),ceilingMs:number=preparationMs){
 if(![preparationMs,executionMs,ceilingMs].every(value=>Number.isSafeInteger(value)&&value>0)||ceilingMs<preparationMs)throw refuseBuildV1("invalid","test-file.finite-cargo-phase-budgets-required");
 const controller=new AbortController();const limit=now()+ceilingMs;let deadline=now()+preparationMs,started=false,failed=false,timer:ReturnType<typeof setTimeout>;
 const fail=(message:string)=>{if(!controller.signal.aborted)controller.abort(Error(message));};
 const arm=()=>{clearTimeout(timer);const left=deadline-now();if(left<=0){fail(started?"Cargo test execution deadline exhausted":"Cargo test preparation deadline exhausted");return;}timer=setTimeout(arm,left);};
 const events=cargoBuildEventsV1(({reason,success})=>{
  if(!started&&!controller.signal.aborted&&reason==="compiler-artifact"&&now()<deadline){deadline=Math.min(limit,now()+preparationMs);arm();return;}
  if(reason!=="build-finished")return;
  if(started){fail("Duplicate Cargo build-finished event");return;}
  if(typeof success!=="boolean"){fail("Invalid Cargo build-finished event");return;}
  if(now()>=deadline){fail("Cargo test preparation deadline exhausted");return;}
  if(!success){failed=true;return;}
  started=true;deadline=now()+executionMs;arm();if(!controller.signal.aborted)onStart();
 });
 arm();
 return {signal:controller.signal,abort:(error:unknown)=>controller.abort(error),write:events.write,finish:()=>{events.finish();if(now()>=deadline&&!controller.signal.aborted)fail(started?"Cargo test execution deadline exhausted":"Cargo test preparation deadline exhausted");if(!started&&!controller.signal.aborted)fail(failed?"Cargo build-finished event was not successful":"Cargo build-finished event missing");if(controller.signal.aborted)throw controller.signal.reason;},dispose:()=>clearTimeout(timer)};
}
