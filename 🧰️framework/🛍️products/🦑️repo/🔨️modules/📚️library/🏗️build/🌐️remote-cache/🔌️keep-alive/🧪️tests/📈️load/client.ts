import {createKeepAliveFetchV1} from "../../🟦️.ts";
const [,, base, mode, workers, seconds]=process.argv,pool=mode==="pool"?createKeepAliveFetchV1():undefined,send=(pool??fetch) as typeof fetch;
const end=Date.now()+Number(seconds)*1000,milliseconds:number[]=[];let errors=0;
await Promise.all(Array.from({length:Number(workers)},async(_,worker)=>{
 for(let turn=0;Date.now()<end;turn++){
  const began=performance.now();
  try{
   const put=turn%5===4,response=await send(`${base}/g1/${put?"cas":"ac"}/${(worker*100000+turn).toString(16).padStart(64,"0")}`,put?{method:"PUT",body:new Uint8Array(2048)}:{});
   await response.arrayBuffer();
  }catch{errors++;}
  milliseconds.push(performance.now()-began);
 }
}));
const at=(share:number):number=>Math.round([...milliseconds].sort((left,right)=>left-right)[Math.min(milliseconds.length-1,Math.floor(milliseconds.length*share))]??0);
console.log(JSON.stringify({requests:milliseconds.length,errors,p50:at(.5),p95:at(.95),p99:at(.99),max:at(1),sockets:pool?.stats().sockets??null}));
process.exit(0);
