/** 📒️ Runs the live baseline of `repo land baseline` with the same ledger and ports, one file per request on fleet workers only: the local test port refuses, so nothing runs on the hub. A file with a current verdict is answered from the ledger (resumable).
 * Usage: bun offload-saturation-baseline.ts <root> <out.jsonl> <width-file> [first-list] [forever]
 * A red file is asked once more on another worker of `<width-file>.serving` before it may enter the ledger: red twice is stored, passed on the second machine is stored as passed and logged as `confirm`, no second answer is not stored.
 * A red without a second answer is kept in `unconfirmed.jsonl` beside `<out.jsonl>` and asked first in the next round and after a restart.
 * With `forever` the queue is filled again when it runs empty (files with a current verdict are answered from the ledger).
 * A verdict that only says a tool is not provisioned on the worker is an infrastructure failure: it is logged with the worker and never written to the ledger.
 * The baseline files named in the first list (one path per line) run before all others. While `<width-file>.allow` holds worker origins (one per line), every request is pinned to the one of them with the fewest of this run's requests, and to the next when that one declines, which keeps the others (low disk, memory danger) out; while it is empty or missing the scheduler places. */
import {appendFileSync,readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const [root,out,widthFile]=[resolve(process.argv[2]!),process.argv[3]!,process.argv[4]!];
const land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landBaselineFilesV1}=await import(join(land,"📒️baseline/⌨️command/🟦️.ts"));
const {landBaselineV1,landBaselineScopeV1}=await import(join(land,"📒️baseline/🟦️.ts"));
const {landRemoteFleetV1}=await import(join(land,"🛰️remote/🟦️.ts"));
const {readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {offloadCheckoutTestV1}=await import(join(land,"../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"));

const allowed=():string[]=>{try{return readFileSync(widthFile+".allow","utf8").split("\n").filter(Boolean);}catch{return [];}};
const held=new Map<string,number>();
const serving=():string[]=>{try{return readFileSync(widthFile+".serving","utf8").split("\n").filter(Boolean);}catch{return [];}};
const avoid=new Map<string,string>();
const elsewhere:ReadonlySet<string>=new Set(["no-idle-machine","no-compatible-worker","queue-timeout"]),pins=4;
const offload=async(input:Parameters<typeof offloadCheckoutTestV1>[0])=>{
 const avoided=avoid.get(input.file),usable=avoided===undefined?allowed():serving().filter(origin=>origin!==avoided);
 if(usable.length===0)return offloadCheckoutTestV1(input);
 const order=usable.map(origin=>({origin,draw:Math.random()})).sort((left,right)=>(held.get(left.origin)??0)-(held.get(right.origin)??0)||left.draw-right.draw).slice(0,pins);
 let last:Awaited<ReturnType<typeof offloadCheckoutTestV1>>|undefined;
 for(const {origin} of order){
  held.set(origin,(held.get(origin)??0)+1);
  try{last=await offloadCheckoutTestV1({...input,claim:undefined,target:{worker:origin}});}finally{held.set(origin,held.get(origin)!-1);}
  if(last.kind!=="local"||!elsewhere.has(last.reason))break;
 }
 return last!;
};
const policy=readLandPolicyV1(),remote=landRemoteFleetV1(root,process.env,{offload},policy);
const note=(row:object):void=>appendFileSync(out,JSON.stringify({at:new Date().toISOString(),...row})+"\n");
const measureOnce=async(request:Parameters<typeof remote>[0])=>{
 const begun=Date.now(),given=await remote(request),unprovisioned=given.kind==="verdict"&&!given.passed&&given.lines.join(" ").includes("is not provisioned on this host"),answer=unprovisioned?{kind:"unavailable" as const,reason:"infrastructure",detail:`${given.worker}: ${given.lines.join(" ")}`.slice(0,600)}:given;
 note({kind:"remote",file:request.gate.paths[0],answer:answer.kind,...answer.kind==="verdict"?{worker:answer.worker,seconds:answer.seconds,passed:answer.passed,lines:answer.passed?[]:answer.lines}:{reason:answer.reason,detail:answer.detail},wallSeconds:Math.round((Date.now()-begun)/1000)});
 return answer;
};
const unconfirmedFile=join(out,"..","unconfirmed.jsonl");
type Unconfirmed=Readonly<{file:string;worker:string;lines:readonly string[];at:string}>;
const unconfirmed=new Map<string,Unconfirmed>((()=>{try{return readFileSync(unconfirmedFile,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as Unconfirmed).map(row=>[row.file,row] as const);}catch{return [];}})());
const keep=(file:string,row?:Unconfirmed):void=>{if(row===undefined&&!unconfirmed.delete(file))return;if(row!==undefined)unconfirmed.set(file,row);writeFileSync(unconfirmedFile,[...unconfirmed.values()].map(entry=>JSON.stringify(entry)+"\n").join(""));};
const port=landBaselineV1({root,remote:async(request:Parameters<typeof remote>[0])=>{
 const first=await measureOnce(request);
 const file=request.gate.paths[0]!;
 if(first.kind!=="verdict")return first;
 if(first.passed){keep(file);return first;}
 const red={file,worker:first.worker,lines:first.lines,at:new Date().toISOString()};
 keep(file,red);
 if(serving().every(origin=>origin===first.worker))return {kind:"unavailable" as const,reason:"unconfirmed",detail:"no second worker serves"};
 avoid.set(file,first.worker);
 const second=await measureOnce(request).finally(()=>avoid.delete(file));
 note({kind:"confirm",file,first:{worker:first.worker,lines:first.lines},second:second.kind==="verdict"?{worker:second.worker,passed:second.passed,lines:second.passed?[]:second.lines}:{reason:second.reason,detail:second.detail}});
 if(second.kind!=="verdict")return {kind:"unavailable" as const,reason:"unconfirmed",detail:second.detail};
 keep(file);
 return second.passed?second:first;
},tests:async()=>{throw Error("local test run is disabled on the hub");},scope:()=>landBaselineScopeV1(root,policy.gates.suiteLaw)});

const listed=process.argv[5]===undefined?undefined:new Set(readFileSync(process.argv[5],"utf8").split("\n").filter(Boolean));
const all=landBaselineFilesV1(root) as readonly string[],files=[...all.filter(file=>listed?.has(file)),...all.filter(file=>!listed?.has(file))];
const reds=():string[]=>[...unconfirmed.keys()].filter(file=>files.includes(file)),ordered=():string[]=>{const first=reds();return [...first,...files.filter(file=>!first.includes(file))];};
const queue=ordered(),width=():number=>{try{const value=Number(readFileSync(widthFile,"utf8"));return Number.isInteger(value)&&value>=0?value:4;}catch{return 4;}};
note({kind:"start",total:files.length,first:files.filter(file=>listed?.has(file)).length,queued:queue.length,width:width()});
const running=new Set<Promise<void>>();let done=0,unverified=0;
const refused=new Map<string,number>(),attempts=5,backoffMilliseconds=30_000;
const forever=process.argv[6]==="forever";
while(forever||queue.length>0||running.size>0){
 if(forever&&queue.length===0&&running.size===0){note({kind:"round",done,unverified});refused.clear();queue.push(...ordered());}
 while(queue.length>0&&running.size<width()){
  const file=queue.shift()!;
  const one:Promise<void>=port({files:[file],language:"en"}).then(async([row]:readonly {status:string;names:readonly string[];reason?:string}[])=>{
   done++;if(row!.status==="unverified"){unverified++;}
   note({kind:"result",file,status:row!.status,names:row!.names,reason:row!.reason,done,unverified,left:queue.length});
   if(row!.status==="unverified"){const times=(refused.get(file)??0)+1;refused.set(file,times);if(times<attempts)queue.push(file);await Bun.sleep(backoffMilliseconds);}
  }).catch((error:unknown)=>note({kind:"error",file,error:String((error as Error)?.message??error).slice(0,300)})).finally(()=>{running.delete(one);});
  running.add(one);
 }
 await Promise.race([...running,Bun.sleep(5_000)]);
}
note({kind:"end",done,unverified});
