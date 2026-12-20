const port=process.argv[2],conc=Number(process.argv[3]),seconds=Number(process.argv[4]),end=Date.now()+seconds*1000,ms:number[]=[];
await Promise.all(Array.from({length:conc},async()=>{while(Date.now()<end){const t=performance.now();const r=await fetch(`http://127.0.0.1:${port}/x`);await r.arrayBuffer();ms.push(performance.now()-t);}}));
const q=(p:number)=>Math.round([...ms].sort((a,b)=>a-b)[Math.min(ms.length-1,Math.floor(ms.length*p))]??0);
console.log(JSON.stringify({n:ms.length,p50:q(.5),p99:q(.99),max:q(1)}));
