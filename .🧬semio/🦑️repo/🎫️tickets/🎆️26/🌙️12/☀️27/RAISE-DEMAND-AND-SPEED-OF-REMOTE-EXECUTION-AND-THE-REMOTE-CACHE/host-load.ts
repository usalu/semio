/** 🌡️ The mean load per core of a machine in the last five minutes, from its published metric rings; prints one number, nothing when unknown. Read only. Usage: bun host-load.ts <machine> */
const {readSeriesV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
const to=Date.now(),ids=["host.cpu.load","host.cpu.cores"],series=readSeriesV1({directory:`/Users/Shared/semio-store/v1/origins/${process.argv[2]}/metrics`,fromMs:to-300_000,toMs:to,ids} as never) as {metrics:Record<string,unknown[]>};
/** Each point is [at, span, level, count, least, most, sum, last, …]; a point that began before the window is left out. */
const mean=(id:string):number|undefined=>{const points=(series.metrics[id]??[]) as number[][],inside=points.filter(point=>point[0]!>=to-300_000),count=inside.reduce((sum,point)=>sum+point[3]!,0);return count===0?undefined:inside.reduce((sum,point)=>sum+point[6]!,0)/count;};
const load=mean("host.cpu.load"),cores=mean("host.cpu.cores")??10;if(load!==undefined)console.log((load/cores).toFixed(3));
