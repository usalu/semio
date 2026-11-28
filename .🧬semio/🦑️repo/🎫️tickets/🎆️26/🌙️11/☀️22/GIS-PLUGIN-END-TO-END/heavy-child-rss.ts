import {readBuildOwnerRegistryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {ownerRegistryDigestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧾️registry-reads/🟨️.mjs";
import {loadedGraphAdmissionFormatV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔐️authority/🟦️.ts";
import {readAdmissionMemoV1,ownersOfAdmissionMemoV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
import * as producer from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs";
import {captureObservedSourceInputsV1,withObservationRoundV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs";
import {spawnSync} from "node:child_process";
const [memoPath,scope,count,mode]=process.argv.slice(2);
const root=process.cwd(),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root))),byName=new Map(registry.owners.map(o=>[o.name,o]));
const memo=await readAdmissionMemoV1(memoPath!,scope!,()=>true);const entries:any[]=[];for await(const e of ownersOfAdmissionMemoV1(memo!))entries.push({suffix:e.suffix,rows:e.rows.length});entries.sort((a,b)=>b.rows-a.rows);
await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();
const rss=(pid:number)=>{const r=spawnSync("ps",["-o","rss=","-p",String(pid)],{encoding:"utf8"});return Math.round(Number(r.stdout.trim()||0)/1024);};
const treeRss=()=>{const r=spawnSync("ps",["-axo","pid=,ppid=,rss="],{encoding:"utf8"}).stdout.trim().split("\n").map(l=>l.trim().split(/\s+/).map(Number));const kids=r.filter(([,ppid])=>ppid===process.pid);const sum=(pid:number):number=>{let t=0;for(const [p,pp,rs] of r)if(pp===pid)t+=rs+sum(p);return t;};return{self:rss(process.pid),children:Math.round(sum(process.pid)/1024)};};
let peakTree=0,peakChild=0;const timer=setInterval(()=>{const t=treeRss();peakTree=Math.max(peakTree,t.self+t.children);peakChild=Math.max(peakChild,t.children);},1000);
const base=treeRss();console.log("[DEBUG] base",JSON.stringify(base));
for(const entry of entries.slice(0,Number(count))){
 const [name,rest]=entry.suffix.split("\0"),[targets,inputs]=JSON.parse(rest!),t=performance.now();
 if(mode==="child"){const answer=await producer.ownerFactsHeavyV1(root,{owner:name,targets,inputs,selection:{kind:"all"},registryDigest:ownerRegistryDigestV1(registry),format:loadedGraphAdmissionFormatV1,epoch:"x"},{reserve:()=>({workers:1,release(){}}) as never}) as any;console.log("[DEBUG] child owner",name,"memoRows",entry.rows,"rows",answer.rows.length,"seconds",((performance.now()-t)/1000).toFixed(1));}
 else{const r=await withObservationRoundV1(()=>captureObservedSourceInputsV1(()=>producer.discoverBuildOwnerAdmissionFactsV1(byName.get(name!),targets,registry,{workspaceRoot:root,selection:{kind:"all"},nativeCache:new Map(),nativeClosures:new Map(),preparationControl:{advance:async()=>{}}},inputs),undefined,false));console.log("[DEBUG] parent owner",name,"memoRows",entry.rows,"rows",r.observations.length,"seconds",((performance.now()-t)/1000).toFixed(1));}
 Bun.gc(true);console.log("[DEBUG] after",JSON.stringify(treeRss()));
}
clearInterval(timer);console.log("[DEBUG] summary",mode,"peakTreeMB",peakTree,"peakChildMB",peakChild,"finalSelf",JSON.stringify(treeRss()));process.exit(0);
