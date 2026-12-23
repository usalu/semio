/** 📒️ Runs the live baseline of `repo land baseline` with the same ledger and ports, one file per request on fleet workers only: the local test port refuses, so nothing runs on the hub. A file with a current verdict is answered from the ledger (resumable).
 * Usage: bun offload-saturation-baseline.ts <root> <out.jsonl> <width-file> [files-list]
 * With a files list (one path per line) only those of the baseline files run, and the run ends when each has a verdict or used its attempts. */
import {appendFileSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";

const [root,out,widthFile]=[resolve(process.argv[2]!),process.argv[3]!,process.argv[4]!];
const land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landBaselineFilesV1}=await import(join(land,"📒️baseline/⌨️command/🟦️.ts"));
const {landBaselineV1,landBaselineScopeV1}=await import(join(land,"📒️baseline/🟦️.ts"));
const {landRemoteFleetV1}=await import(join(land,"🛰️remote/🟦️.ts"));
const {readLandPolicyV1}=await import(join(land,"🟦️.ts"));

const policy=readLandPolicyV1(),remote=landRemoteFleetV1(root,process.env,{},policy);
const note=(row:object):void=>appendFileSync(out,JSON.stringify({at:new Date().toISOString(),...row})+"\n");
const port=landBaselineV1({root,remote:async(request:Parameters<typeof remote>[0])=>{
 const begun=Date.now(),answer=await remote(request);
 note({kind:"remote",file:request.gate.paths[0],answer:answer.kind,...answer.kind==="verdict"?{worker:answer.worker,seconds:answer.seconds,passed:answer.passed,lines:answer.passed?[]:answer.lines}:{reason:answer.reason,detail:answer.detail},wallSeconds:Math.round((Date.now()-begun)/1000)});
 return answer;
},tests:async()=>{throw Error("local test run is disabled on the hub");},scope:()=>landBaselineScopeV1(root,policy.gates.suiteLaw)});

const listed=process.argv[5]===undefined?undefined:new Set(readFileSync(process.argv[5],"utf8").split("\n").filter(Boolean));
const files:readonly string[]=(landBaselineFilesV1(root) as readonly string[]).filter(file=>listed===undefined||listed.has(file));
const queue=[...files],width=():number=>{try{const value=Number(readFileSync(widthFile,"utf8"));return Number.isInteger(value)&&value>=0?value:4;}catch{return 4;}};
note({kind:"start",total:files.length,queued:queue.length,width:width()});
const running=new Set<Promise<void>>();let done=0,unverified=0;
const refused=new Map<string,number>(),attempts=5,backoffMilliseconds=30_000;
while(queue.length>0||running.size>0){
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
