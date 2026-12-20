const url=process.argv[2]??"http://192.168.178.70:6094/healthz",seconds=Number(process.argv[3]??1800);
const end=Date.now()+seconds*1000;let window:number[]=[],st:Record<string,number>={},lastReport=Date.now(),lagMax=0,expected=performance.now()+100;
setInterval(()=>{const now=performance.now();lagMax=Math.max(lagMax,now-expected);expected=now+100;},100);
const q=(a:number[],p:number)=>{const s=[...a].sort((x,y)=>x-y);return s.length?Math.round(s[Math.min(s.length-1,Math.floor(s.length*p))]!):0;};
while(Date.now()<end){
 const t=performance.now();
 try{const r=await fetch(url,{signal:AbortSignal.timeout(15000)});await r.text();st[r.status]=(st[r.status]??0)+1;}catch{st.throw=(st.throw??0)+1;}
 const ms=performance.now()-t;window.push(ms);if(ms>500)console.log(new Date().toISOString(),"slow",Math.round(ms),"ms; own loop lag max",Math.round(lagMax));
 if(Date.now()-lastReport>=60000){console.log(new Date().toISOString(),"minute n",window.length,"p50",q(window,.5),"p95",q(window,.95),"p99",q(window,.99),"max",q(window,1),JSON.stringify(st),"own loop lag max",Math.round(lagMax));window=[];st={};lastReport=Date.now();lagMax=0;}
 await new Promise(r=>setTimeout(r,200));
}
