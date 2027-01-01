import {readFileSync,readdirSync,existsSync,statSync} from "node:fs";
import {spawnSync} from "node:child_process";
const H="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/";
const h=await import(H+"🚑️healer/🟨️.mjs"),l=await import(H+"🚑️healer/🔁️loop/🟨️.mjs"),me=await import(H+"🕸️mesh/🟨️.mjs");
const store="/Users/Shared/semio-store",O=store+"/v1/origins/",J=f=>{try{return JSON.parse(readFileSync(f,"utf8"));}catch{return undefined;}},now=Date.now();
const off=["02","03","06","08","11","12","17","20","22"].map(x=>"g1-m"+x),silent=["04","05","09","13","19"].map(x=>"g1-m"+x);
const pinned=h.healPinnedV1(store,now),pinnedBootVersion=h.healPinnedBootVersionV1(store,pinned);
console.log("time",new Date().toLocaleTimeString("de-CH"),"pinned",pinned?.slice(0,12),"boot",pinnedBootVersion);
const targets=[];
for(const m of off){
 const r=spawnSync("repo",["fleet","mesh","call",m,"status","--json"],{encoding:"utf8",timeout:60000,cwd:"/Users/ueli/Documents/semio",env:{...process.env,SEMIO_LANGUAGE:"en"}});let status=null;
 try{const t=r.stdout.slice(r.stdout.indexOf('{"ok"'));let d=0,i=0,q=false;for(;i<t.length;i++){const c=t[i];if(q){if(c==="\\")i++;else if(c==='"')q=false;}else if(c==='"')q=true;else if(c==="{")d++;else if(c==="}"&&--d===0)break;}status=JSON.parse(t.slice(0,i+1)).result;}catch{}
 const at=J(O+m+"/attest.json"),ac=J(O+m+"/activity.json"),ne=J(O+m+"/newer-code.json");
 targets.push({origin:m,attest:at===undefined?null:{ageMs:Math.max(0,now-at.wallMs),digest:at.daemonDigest??"",kind:h.healDigestKindV1(store,at.daemonDigest),stalledMs:h.healStalledV1(ac,m)},activity:h.healActivityV1(ac,m,Date.now()),retired:false,newerCode:ne===undefined?null:{state:String(ne.state),ageMs:Math.max(0,now-(ne.atMs??ne.wallMs??0))},reachable:status!==null,status,macs:[]});
}
const input={nowMs:now,pinned,pinnedBootVersion,hourCount:0,history:{},targets};
for(const t of targets){
 const order=[];const history={};for(let k=0;k<8;k++){const p=h.healPlanV1({...input,targets:[t],history});if(!p.length)break;order.push(p[0].action);history[`${t.origin}|${p[0].action}`]=now;}
 const v=l.healLoopVerdictV1({nowMs:now,retired:false,reachable:t.reachable,unmeshed:false,failure:null,status:t.status,readyAgeMs:null,beatAgeMs:t.attest?.ageMs,lastHeardMs:0,memory:null});
 const f=t.status?.boot?.facts;console.log(t.origin,"free",t.status?(t.status.diskFreeBytes/2**30).toFixed(1):"?","| attest min",Math.round((t.attest?.ageMs??0)/60000),"stalled min",t.attest?.stalledMs==null?null:Math.round(t.attest.stalledMs/60000),"activity s",Math.round((t.activity?.ageMs??0)/1000),"progressing",h.healProgressingV1(t.activity,12e5),"| health s",Math.round((f?.health?.ageMs??-1)/1000),"beat s",Math.round((f?.beat?.ageMs??-1)/1000),"wedged",h.healWedgedV1(t.status),"| sync",JSON.stringify(f?.sync),"resync",JSON.stringify(f?.resync),"| ORDER",order.join(" > ")||"nothing","| loop",v.state,v.action);
}
const mp=me.meshPolicyV1,roster=readdirSync(store+"/v1/fleet/mesh/roster").filter(n=>n.endsWith(".json")&&!n.startsWith("._")).map(n=>J(store+"/v1/fleet/mesh/roster/"+n)).filter(Boolean);console.log("roster",roster.map(x=>x.originId).join(" "));
const enrolled=h.healEnrolledV1(store,now,mp),un=h.healUnmeshedV1(enrolled,roster,now);console.log("unmeshed",un.map(r=>`${r.originId}(${r.reason}, attest ${r.attestAgeMs===null?"never":Math.round(r.attestAgeMs/36e5)+" h"})`).join(", "));
const healers=roster.map(x=>x.originId).filter(o=>{const s=J(O+o+"/mesh.json");return s&&now-s.wallMs<=6e5;});console.log("healers now",healers.join(" "));
const plan=new Map();for(const self of healers)for(const p of h.healDirectPlanV1({unmeshed:un,pinned,healers,self,history:{},nowMs:now,budget:12,busy:[]}))plan.set(p.peer,`${p.action} mode ${p.mode}`);console.log("direct orders after the pause:",[...plan].map(x=>x.join(": ")).join(" | ")||"none");
for(const m of silent){const d=J(O+m+"/supervisor-restart.json"),a=J(O+m+"/attest.json");console.log(m,"in roster",roster.some(x=>x.originId===m),"order lying there",d?JSON.stringify({by:d.by,mode:d.mode,at:new Date(d.wallMs).toLocaleString("de-CH")}):"none","assigned",h.healAssigneesV1(m,healers,2).join(","));}
