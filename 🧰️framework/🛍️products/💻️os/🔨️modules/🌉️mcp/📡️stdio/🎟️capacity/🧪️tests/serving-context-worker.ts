/** 👶️ Stands for a preparing process under the real root capacity frame: its input was opened outside the frame, and the steps after `leave` run in the event of that input which ends the preparer, as the front's messages do: its end when the client left, a message when the preparer retires. */
import {createMcpServingCapacityV1} from "../serving.ts";
import * as routing from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const steps=JSON.parse(process.argv[2]!) as string[],by=process.argv[3]==="retires"?"data":"end",say=(line:string)=>void process.stdout.write(line+"\n");
const left=new Promise<(run:()=>Promise<void>)=>void>(done=>{let run:(()=>Promise<void>)|undefined,ended=false;process.stdin.once(by,()=>{ended=true;void run?.();}).resume();done(body=>{run=body;if(ended)void body();});});
const port={serve:async()=>{say("serve");return true;},rebuild:async()=>{say("rebuild");return true;}};
const envelope=routing.createScriptProcessEnvelope({version:1,owner:"fixture:serving-context",maximumElapsedMilliseconds:0},{},Date.now());
await routing.withScriptProcessEnvelope(envelope,async original=>{
 await routing.withScriptInvocationCapacityV1(original,{},async()=>{
  const owner=createMcpServingCapacityV1(routing.scriptInvocationServiceCapacityV1(original));
  let end:(()=>void)|undefined;
  const settle=()=>new Promise<void>(done=>setTimeout(done,10));
  const take=async(step:string)=>{if(step==="begin")end=await owner.begin(new AbortController().signal);else if(step==="ready")owner.ready();else end!();await settle();};
  const cut=steps.indexOf("leave");
  for(const step of steps.slice(0,cut))await take(step);
  const onLeave=await left;
  await new Promise<void>((done,refuse)=>{onLeave(async()=>{try{for(const step of steps.slice(cut+1))await take(step);done();}catch(error){refuse(error);}});say("waiting");});
  await owner.close();
  say("closed");
 },undefined,port);
});
process.exit(0);
