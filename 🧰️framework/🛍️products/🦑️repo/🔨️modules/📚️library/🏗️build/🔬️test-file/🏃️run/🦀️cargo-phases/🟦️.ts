import {StringDecoder} from "node:string_decoder";

/** 🦀️ Preserves the selected Cargo test and requests Cargo's machine-readable build boundary. */
export function cargoTestArgumentsV1(args:readonly string[]):readonly string[]{
 const cargo=args.indexOf("--"),boundary=args.indexOf("--",cargo+1);
 if(args[0]!=="cargo"||cargo<1||args[cargo+1]!=="test")throw Error("Exact Cargo test selection required");
 const head=args.slice(0,boundary<0?undefined:boundary);
 if(head.includes("--no-run")||head.some(arg=>arg==="--message-format"||arg.startsWith("--message-format=")))throw Error("Cargo test execution requires its own message format");
 return Object.freeze([...head,"--message-format=json-render-diagnostics",...(boundary<0?[]:args.slice(boundary))]);
}

/** 📈 Multiplies the Cargo preparation idle window into its absolute ceiling, so a long progressing cold build is never killed while a stalled one still is. */
export const CARGO_PREPARATION_CEILING_FACTOR_V1=4;

/** ⏱️ Enforces distinct monotonic preparation and execution budgets from Cargo's exact successful build boundary; each `compiler-artifact` event renews the preparation window up to `ceilingMs`. */
export function cargoTestDeadlineV1(preparationMs:number,executionMs:number,onStart:()=>void,now:()=>number=()=>performance.now(),ceilingMs:number=preparationMs){
 if(![preparationMs,executionMs,ceilingMs].every(value=>Number.isSafeInteger(value)&&value>0)||ceilingMs<preparationMs)throw Error("Finite Cargo phase budgets required");
 const controller=new AbortController(),decoder=new StringDecoder("utf8");const limit=now()+ceilingMs;let deadline=now()+preparationMs,started=false,failed=false,pending="",discard=false,timer:ReturnType<typeof setTimeout>;
 const fail=(message:string)=>{if(!controller.signal.aborted)controller.abort(Error(message));};
 const arm=()=>{clearTimeout(timer);const left=deadline-now();if(left<=0){fail(started?"Cargo test execution deadline exhausted":"Cargo test preparation deadline exhausted");return;}timer=setTimeout(arm,left);};
 const line=(value:string)=>{let event:unknown;try{event=JSON.parse(value);}catch{return;}if(!event||typeof event!=="object")return;
  if(!started&&!controller.signal.aborted&&(event as {reason?:unknown}).reason==="compiler-artifact"&&now()<deadline){deadline=Math.min(limit,now()+preparationMs);arm();return;}
  if((event as {reason?:unknown}).reason!=="build-finished")return;
  if(started){fail("Duplicate Cargo build-finished event");return;}
  const success=(event as {success?:unknown}).success;
  if(typeof success!=="boolean"){fail("Invalid Cargo build-finished event");return;}
  if(now()>=deadline){fail("Cargo test preparation deadline exhausted");return;}
  if(!success){failed=true;return;}
  started=true;deadline=now()+executionMs;arm();if(!controller.signal.aborted)onStart();
 };
 const consume=(text:string)=>{for(const part of text.split(/(?<=\n)/u)){if(!discard){pending+=part;if(pending.length>65536){pending="";discard=true;}}if(part.endsWith("\n")){if(!discard)line(pending.trimEnd());pending="";discard=false;}}};
 const write=(bytes:Uint8Array)=>consume(decoder.write(Buffer.from(bytes)));
 arm();
 return {signal:controller.signal,abort:(error:unknown)=>controller.abort(error),write,finish:()=>{consume(decoder.end());if(now()>=deadline&&!controller.signal.aborted)fail(started?"Cargo test execution deadline exhausted":"Cargo test preparation deadline exhausted");if(!started&&!controller.signal.aborted)fail(failed?"Cargo build-finished event was not successful":"Cargo build-finished event missing");if(controller.signal.aborted)throw controller.signal.reason;},dispose:()=>clearTimeout(timer)};
}
