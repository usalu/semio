import http from "node:http";
const port=process.argv[2],conc=Number(process.argv[3]),seconds=Number(process.argv[4]),end=Date.now()+seconds*1000,ms=[];
const agent=new http.Agent({keepAlive:true,maxSockets:conc});
const one=()=>new Promise(resolve=>{const t=performance.now();http.get({host:"127.0.0.1",port,path:"/x",agent},res=>{res.resume();res.on("end",()=>{ms.push(performance.now()-t);resolve();});}).on("error",()=>resolve());});
await Promise.all(Array.from({length:conc},async()=>{while(Date.now()<end)await one();}));
const q=p=>Math.round([...ms].sort((a,b)=>a-b)[Math.min(ms.length-1,Math.floor(ms.length*p))]??0);
console.log(JSON.stringify({n:ms.length,p50:q(.5),p99:q(.99),max:q(1)}));
