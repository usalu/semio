import {test} from "bun:test";
import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {hostname} from "node:os";
const find=():string|undefined=>{for(let at=import.meta.dir;at!==dirname(at);at=dirname(at)){const u=join(at,".cache/b/r/m/u");if(existsSync(u))return u;}return undefined;};
const q=(a:number[],p:number)=>a.length===0?0:a.sort((x,y)=>x-y)[Math.min(a.length-1,Math.floor(a.length*p))]!;
test("probe",()=>{const out:string[]=[];const log=(...a:unknown[])=>out.push(a.join(" "));
 const u=find();log("HOST",hostname(),"U",u);if(!u)return;
 const x=join(u,"x"),since=Date.now()-6*3600e3,crates=new Map<string,number>(),reasons=new Map<string,number>(),gaps=new Map<string,number>(),gone:number[]=[],pub:number[]=[],goneAt:number[]=[];
 for(const f of readdirSync(x).filter(n=>n.endsWith(".jsonl"))){
  const p=join(x,f);if(statSync(p).mtimeMs<since)continue;
  for(const l of readFileSync(p,"utf8").split("\n")){
   if(!l.includes("remote-"))continue;let r:any;try{r=JSON.parse(l);}catch{continue;}
   if(r.atMs<since)continue;
   const reason=String(r.reason??"").split(":")[0]!.slice(0,40),k=r.kind+" "+reason;reasons.set(k,(reasons.get(k)??0)+1);
   if(reason==="key-incomplete"||reason==="path-dependent"){const c=reason+" "+r.crate+" "+String(r.reason).slice(reason.length+2,reason.length+110);crates.set(c,(crates.get(c)??0)+1);}
   if(reason==="key-incomplete"){const g=String(r.reason).slice(16,260);gaps.set(g,(gaps.get(g)??0)+1);}
   if(reason==="upload-entry-gone"){gone.push(r.waitedMs);goneAt.push(r.atMs);}
   if(r.kind==="remote-publish")pub.push(r.waitedMs);
  }
 }
 log("REASONS",JSON.stringify([...reasons].sort((a,b)=>b[1]-a[1]).slice(0,25)));
 log("GAPS",JSON.stringify([...gaps].sort((a,b)=>b[1]-a[1]).slice(0,12)));
 log("CRATES",JSON.stringify([...crates].sort((a,b)=>b[1]-a[1]).slice(0,25)));
 log("GONE n",gone.length,"waited p50/p90/max s",q(gone,.5)/1000,q(gone,.9)/1000,q(gone,1)/1000,"first/last",new Date(Math.min(...goneAt,Date.now())).toISOString(),new Date(Math.max(0,...goneAt)).toISOString());
 log("PUBLISH n",pub.length,"waited p50/p90/max s",q(pub,.5)/1000,q(pub,.9)/1000,q(pub,1)/1000);
 try{const r=readFileSync(join(u,"retention.jsonl"),"utf8").trim().split("\n").slice(-6).map(l=>{const j=JSON.parse(l);return {at:new Date(j.sweptAt).toISOString(),mode:j.mode,entries:j.entries,live:j.live,stale:j.stale,retired:j.retired,aged:j.aged,surplus:j.surplus};});log("RETENTION",JSON.stringify(r));}catch(e){log("RETENTION none");}
 try{log("GC",readFileSync(join(u,"gc.log"),"utf8").trim().split("\n").slice(-6).join(" | ").slice(0,900));}catch{}
 try{log("SPOOL",readdirSync(join(u,"f","spool")).length);}catch{}
 try{for(const n of readdirSync(u))if(n==="f"||n==="fl"||n==="s")log("DIR",n,readdirSync(join(u,n)).slice(0,12).join(","));}catch{}
 throw new Error("\n"+out.join("\n"));
});
