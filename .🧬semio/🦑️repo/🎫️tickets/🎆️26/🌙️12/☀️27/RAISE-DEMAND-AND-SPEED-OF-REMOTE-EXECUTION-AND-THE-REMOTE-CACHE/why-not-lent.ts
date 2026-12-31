/** 🏠️ Why units of a machine stayed at home in a time window, from its published metric rings. Read only. Usage, from the checkout root on the hub: bun why-not-lent.ts <begin ISO> <end ISO> <machine>... */
const L="/Users/ueli/Documents/semio/";
const {readSeriesV1}=await import(L+"🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
const {pointShareV1}=await import(L+"🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🪟️windows/🟦️.ts");
const text=await Bun.file(L+"🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json").text();
const ids=[...new Set([...text.matchAll(/"id": ?"((?:build\.units|exec)\.[a-z0-9.-]+)"/gu)].map(row=>row[1]!))],[begin,end,...machines]=process.argv.slice(2),from=Date.parse(begin!),to=Date.parse(end!);
for(const machine of machines){
 const series=readSeriesV1({directory:`/Users/Shared/semio-store/v1/origins/${machine}/metrics`,fromMs:from,toMs:to,ids} as never) as {metrics:Record<string,unknown[]>},row:Record<string,number>={};
 for(const id of ids){let sum=0;for(const point of series.metrics[id]??[])sum+=pointShareV1(point as never,from,to);if(Math.round(sum)!==0)row[id]=Math.round(sum);}
 console.log(machine,JSON.stringify(row));
}
