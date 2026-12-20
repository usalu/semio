const url=process.argv[2]!,seconds=Number(process.argv[3]??20),end=Date.now()+seconds*1000,ms:number[]=[];const slow:string[]=[];const start=Date.now();
while(Date.now()<end){const t=performance.now();try{const r=await fetch(url);await r.arrayBuffer();}catch{}const d=performance.now()-t;ms.push(d);if(d>500)slow.push(Math.round((Date.now()-start)/100)/10+"s:"+Math.round(d));await new Promise(r=>setTimeout(r,100));}
const q=(p:number)=>Math.round([...ms].sort((a,b)=>a-b)[Math.min(ms.length-1,Math.floor(ms.length*p))]??0);
console.log("probe",JSON.stringify({n:ms.length,p50:q(.5),p95:q(.95),p99:q(.99),max:q(1)}),slow.join(" "));
