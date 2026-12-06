import {spawn} from "node:child_process";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const [bun,client,clients,maxConcurrent,pollMs,workMs]=process.argv.slice(2);
const rows=(d,n)=>readdirSync(d).filter(f=>f.startsWith(n+".")).flatMap(f=>readFileSync(join(d,f),"utf8").split("\n").filter(Boolean).map(l=>JSON.parse(l)));
const pct=(v,s)=>v.length?[...v].sort((a,b)=>a-b)[Math.min(v.length-1,Math.ceil(v.length*s)-1)]:0;
const dir=mkdtempSync(join(tmpdir(),"sched-bench-")),startAt=Date.now()+1500,t0=startAt;
const codes=await Promise.all(Array.from({length:+clients},(_,i)=>new Promise(r=>{const c=spawn(bun,[client,dir,"agent"+String(i).padStart(2,"0"),String(startAt),maxConcurrent,"1",pollMs,workMs],{stdio:["ignore","ignore","inherit"]});c.on("close",x=>r(x??1));})));
const m=rows(dir,"measure"),ex=rows(dir,"executed"),res=rows(dir,"results");
const locked=m.filter(r=>r.path==="locked"),holds=locked.map(r=>r.heldMs),waits=locked.map(r=>r.waitedMs),hb=m.filter(r=>r.operation==="heartbeat");
const f=x=>Math.round(x*10)/10;
console.log(JSON.stringify({clients:+clients,maxConcurrent:+maxConcurrent,pollMs:+pollMs,workMs:+workMs,codesOk:codes.every(c=>c===0),results:res.filter(r=>r.exit==="ok").length,executed:ex.length,
 wallMs:Math.max(...ex.map(r=>r.end))-t0,lockedTx:locked.length,lockFreePolls:m.filter(r=>r.path==="lock-free").length,heartbeatPolls:hb.length,heartbeatLocked:hb.filter(r=>r.path==="locked").length,
 holdMs:{p50:f(pct(holds,.5)),p95:f(pct(holds,.95)),max:f(Math.max(...holds))},waitMs:{p50:f(pct(waits,.5)),p95:f(pct(waits,.95)),max:f(Math.max(...waits))},
 firstGrantToLastEndMs:null}));
rmSync(dir,{recursive:true,force:true});
