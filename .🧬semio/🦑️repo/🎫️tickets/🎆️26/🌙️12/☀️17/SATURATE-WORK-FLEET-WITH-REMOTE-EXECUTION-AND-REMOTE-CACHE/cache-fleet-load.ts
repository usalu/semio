import {remoteCacheFetchV1,resolveRemoteCacheV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const workspace="/Users/ueli/Documents/semio",environment={...process.env,SEMIO_WORKSPACE_ROOT:workspace} as Record<string,string|undefined>;
const cache=resolveRemoteCacheV1(environment as never,{root:workspace});
const fetcher=remoteCacheFetchV1({...environment,...cache!.environment} as never,{retryRefused:false,root:workspace});
const endpoint=cache!.contract.endpoint,instance=cache!.contract.instance,concurrency=Number(process.argv[2]??100),seconds=Number(process.argv[3]??60),mix=process.argv[4]??"mixed";
const stats:Record<string,{n:number;ms:number[];ra:Record<string,number>}>={};
const end=Date.now()+seconds*1000;let n=0;
const rec=(k:string,ms:number,ra?:string|null)=>{const s=stats[k]??={n:0,ms:[],ra:{}};s.n++;s.ms.push(ms);if(ra)s.ra[ra]=(s.ra[ra]??0)+1;};
const hex=()=>("0".repeat(63)+(n++).toString(16)).slice(-64);
const call=async(label:string,url:string,init?:RequestInit)=>{const t=performance.now();try{const r=await fetcher(url,init);await r.arrayBuffer().catch(()=>{});rec(label+" "+r.status,performance.now()-t,r.headers.get("retry-after"));}catch(e){rec(label+" throw",performance.now()-t);}};
const worker=async(i:number)=>{while(Date.now()<end){
 const r=i%10;
 if(mix==="head"||r<5)await call("head-cas",endpoint+"/"+instance+"/cas/"+hex(),{method:"HEAD"});
 else if(r<7)await call("get-cas",endpoint+"/"+instance+"/cas/"+hex());
 else await call("get-ac",endpoint+"/"+instance+"/ac/"+hex());
}};
const probe=async()=>{while(Date.now()<end){await call("healthz",endpoint+"/healthz");await new Promise(r=>setTimeout(r,250));}};
await Promise.all([...Array.from({length:concurrency},(_,i)=>worker(i)),probe()]);
const q=(a:number[],p:number)=>{const s=[...a].sort((x,y)=>x-y);return Math.round(s[Math.min(s.length-1,Math.floor(s.length*p))]??0);};
let total=0;for(const[k,s]of Object.entries(stats).sort()){total+=s.n;console.log(k.padEnd(22),String(s.n).padStart(7),"p50",q(s.ms,.5),"p95",q(s.ms,.95),"p99",q(s.ms,.99),"max",q(s.ms,1),JSON.stringify(s.ra));}
console.log("total",total,"rps",Math.round(total/seconds));
