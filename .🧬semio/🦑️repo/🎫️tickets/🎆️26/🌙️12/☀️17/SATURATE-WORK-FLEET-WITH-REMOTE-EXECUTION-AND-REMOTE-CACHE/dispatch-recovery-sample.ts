import {readFileSync} from "node:fs";
import {join} from "node:path";
const root=process.argv[2]!,seconds=Number(process.argv[3]??150),base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {remoteCacheFetchV1}=await import(join(base,"🌐️remote-cache/🛰️fleet/🟦️.ts"));
const call=remoteCacheFetchV1({...process.env,SEMIO_WORKSPACE_ROOT:root},{root,audience:"execution",roleOf:()=>"submit"});
const seen=new Map<string,string>();let samples=0,serving=0,recovering=0;
for(const end=Date.now()+seconds*1000;Date.now()<end;await Bun.sleep(2000)){
 try{
  const status=await (await call("http://192.168.178.70:8981/status",{signal:AbortSignal.timeout(8000)})).json() as {workers:{origin:string;properties:{name:string}[]}[]};
  const recovery=new Set(status.workers.filter(w=>w.properties.some(p=>p.name==="semio-serving")).map(w=>w.origin));
  samples++;recovering+=recovery.size;serving+=status.workers.length-recovery.size;
  for(const o of JSON.parse(readFileSync(join(root,".cache/f/sidecars/build-scheduler.operations.json"),"utf8")).operations)if(o.stage==="EXECUTING"&&recovery.has(o.worker?.origin)){const names=new Map(o.platform.map((p:any)=>[p.name,p.value]));seen.set(o.id,names.has("semio-checkout-test")?"test":names.has("semio-operation")?`operation:${names.get("semio-operation")}`:`unit:${names.get("semio-offload-format")}`);}
 }catch(error){console.log(String(error).slice(0,120));}
}
const count:Record<string,number>={};for(const kind of seen.values())count[kind]=(count[kind]??0)+1;
console.log(JSON.stringify({samples,meanServing:+(serving/samples).toFixed(1),meanRecovery:+(recovering/samples).toFixed(1),placedOnRecoveryWorkers:count}));
