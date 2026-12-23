/** 📈️ Samples the scheduler's fleet load and every worker's serving verdict from the hub's fleet store, one JSON line per sample: executing and queued units, reported remote runs, refusal counters, and which workers serve or why not and what the fleet jobs' grants book and measure.
 * Usage: bun offload-saturation-units.ts <root> <out.jsonl> <seconds-between> <samples> */
import {appendFileSync,readFileSync,readdirSync} from "node:fs";
import {join,resolve} from "node:path";

const [root,out,every,samples]=[resolve(process.argv[2]!),process.argv[3]!,Number(process.argv[4]),Number(process.argv[5])];
const status=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts"));
const origins="/Users/Shared/semio-store/v1/origins";
const serving=()=>readdirSync(origins).flatMap(origin=>{
 try{const row=JSON.parse(readFileSync(join(origins,origin,"serving.json"),"utf8"));return Date.now()-row.updatedMs<600_000?[{origin,serves:row.verdict.serves as boolean,reason:row.verdict.reason as string}]:[];}catch{return [];}
});
const fleetGrants=()=>readdirSync(origins).flatMap(origin=>{
 try{const file=JSON.parse(readFileSync(join(origins,origin,"grants.json"),"utf8"));return (file.top as {operation:string}[]).filter(row=>row.operation==="remote-execution").map(row=>({origin,...row}));}catch{return [];}
});
for(let index=0;index<samples;index++){
 const at=new Date().toISOString(),workers=serving();
 try{
  const {table}=await status.readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:20_000});
  appendFileSync(out,JSON.stringify({at,executing:table.executing,queued:table.queued,refusals:table.refusals,running:table.machines.reduce((sum:number,row:{worker:{running:number}})=>sum+row.worker.running,0),serving:workers.filter(row=>row.serves).length,workers,grants:fleetGrants()})+"\n");
 }catch(error){appendFileSync(out,JSON.stringify({at,error:String((error as Error)?.message??error).slice(0,200),serving:workers.filter(row=>row.serves).length,workers})+"\n");}
 await Bun.sleep(every*1000);
}
