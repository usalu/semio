import {mkdtempSync,mkdirSync,writeFileSync,utimesSync,readFileSync,readdirSync} from "node:fs";
import {tmpdir} from "node:os";import {join} from "node:path";
import {followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const store=mkdtempSync(join(tmpdir(),"p-")),fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,logFiles:[] as string[]};
const mk=(n:string)=>({worktree:mkdtempSync(join(tmpdir(),n+"-")),storeRoot:store,originId:n,groupId:"g1",...fast});
const a=mk("a"),b=mk("b");await seedV1(a);const ra0=await openReplicaV1(a);
await joinV1(b);const rb=await openReplicaV1(b);const ra=ra0;
const w=(o:any,t:string,m:number)=>{writeFileSync(join(o.worktree,"x.txt"),t);utimesSync(join(o.worktree,"x.txt"),m,m);};
const ev:any[]=[];
w(a,"from a\n",1700000000);w(b,"from b\n",1700000010);
const r=await Promise.all([publishOnceV1(ra,undefined,["x.txt"]),publishOnceV1(rb,undefined,["x.txt"])]);console.log("pub",r.map((x:any)=>x.published));
for(let i=0;i<3;i++){await followOnceV1(ra);await followOnceV1(rb);}
console.log(readFileSync(join(a.worktree,"x.txt"),"utf8"),readFileSync(join(b.worktree,"x.txt"),"utf8"));
for(const o of ["a","b"]){try{const d=join(store,"v1","origins",o,"segments");for(const f of readdirSync(d))console.log(o,readFileSync(join(d,f),"utf8").slice(0,300));}catch{}}
process.exit(0);
