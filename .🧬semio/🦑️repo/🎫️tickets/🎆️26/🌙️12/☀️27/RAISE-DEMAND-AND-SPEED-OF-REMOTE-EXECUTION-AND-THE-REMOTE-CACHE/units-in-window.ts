/** 🪟️ What one machine's unit cache did in a time window, from its published metric rings: compiled, restored, stored, questions and refusals of the shared cache, uploads. Read only. Usage: bun units-in-window.ts <worker> <begin ISO> <end ISO> [...more triples] */
const {readSeriesV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
const {pointShareV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🪟️windows/🟦️.ts");
const catalogue=(await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json",{with:{type:"json"}})).default as unknown as {metrics?:{id:string}[]};
const ids=["build.units.compiled","build.units.restored.fleet","build.units.restored.local","build.units.stored","cache.remote.ac.hit","cache.remote.ac.miss","cache.remote.ac.put","cache.remote.cas.hit","cache.remote.cas.put","cache.refused.full","cache.refused.timeout","cache.remote.refused"];
for(let at=2;at+2<process.argv.length;at+=3){
 const [worker,begin,end]=process.argv.slice(at,at+3) as [string,string,string],from=Date.parse(begin),to=Date.parse(end),series=readSeriesV1({directory:`/Users/Shared/semio-store/v1/origins/${worker}/metrics`,fromMs:from,toMs:to,ids} as never) as {metrics:Record<string,unknown[]>},row:Record<string,number>={};
 for(const id of ids){let sum=0;for(const point of series.metrics[id]??[])sum+=pointShareV1(point as never,from,to);if(Math.round(sum*10)/10!==0)row[id]=Math.round(sum*10)/10;}
 console.log(worker,begin.slice(11,19),end.slice(11,19),JSON.stringify(row));
}
