const url=process.argv[2]??"http://192.168.178.70:6094/healthz",seconds=Number(process.argv[3]??30);
const end=Date.now()+seconds*1000,ms:number[]=[],st:Record<string,number>={};
while(Date.now()<end){const t=performance.now();try{const r=await fetch(url,{signal:AbortSignal.timeout(10000)});await r.text();st[r.status]=(st[r.status]??0)+1;}catch{st.throw=(st.throw??0)+1;}ms.push(performance.now()-t);await new Promise(r=>setTimeout(r,100));}
ms.sort((a,b)=>a-b);const q=(p:number)=>Math.round(ms[Math.min(ms.length-1,Math.floor(ms.length*p))]!);
console.log("plain healthz",JSON.stringify(st),"n",ms.length,"p50",q(.5),"p95",q(.95),"p99",q(.99),"max",q(1));
