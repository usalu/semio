/** 📸️ One snapshot of the lending for the quarter-hour table: the scheduler's lasting counters per machine, why it was refused (`refusals` of the live table), and what each machine's unit cache did in the last window. Read only; prints one line of JSON. Usage, from the checkout root on the hub: bun quarter-snapshot.ts <begin ms> <end ms> */
import {readFileSync,readdirSync,existsSync} from "node:fs";
const L="/Users/ueli/Documents/semio/",O="/Users/Shared/semio-store/v1/origins/";
const {readRemoteExecutionFleetLoadV1}=await import(L+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts");
const {readSeriesV1}=await import(L+"🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
const {pointShareV1}=await import(L+"🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🪟️windows/🟦️.ts");
const from=Number(process.argv[2]),to=Number(process.argv[3]),ids={compiled:"build.units.compiled",restoredFleet:"build.units.restored.fleet",restoredHere:"build.units.restored.local",stored:"build.units.stored",asked:"cache.remote.ac.hit"};
const counters=JSON.parse(readFileSync(L+".cache/f/sidecars/build-scheduler.counters.json","utf8")).groups as Record<string,Record<string,number>>;
const load=await readRemoteExecutionFleetLoadV1({root:process.cwd(),environment:process.env,timeoutMilliseconds:20000}).catch(()=>undefined) as any,table=new Map((load?.table?.machines??[]).map((row:any)=>[row.origin,row]));
const machines:Record<string,unknown>={};
for(const origin of readdirSync(O).filter(name=>/^g1-(m\d\d|server)$/u.test(name)).sort()){
 const lent=counters[`offload.${origin}`]??{},row=table.get(origin) as any,did:Record<string,number>={};
 if(existsSync(O+origin+"/metrics")){const series=readSeriesV1({directory:O+origin+"/metrics",fromMs:from,toMs:to,ids:Object.values(ids)} as never) as {metrics:Record<string,unknown[]>};for(const [name,id] of Object.entries(ids)){let sum=0;for(const point of series.metrics[id]??[])sum+=pointShareV1(point as never,from,to);did[name]=Math.round(sum);}}
 machines[origin]={in:lent.offloadedIn??0,out:lent.offloadedOut??0,refused:lent.refused??0,...did,...row===undefined?{}:{state:row.worker.state,freeMegabytes:row.freeMegabytes,why:row.refusals}};
}
console.log(JSON.stringify({from,to,at:Date.now(),machines}));
