import {load} from "./wipe-recovery-load.ts";
const {snap,events}=await load();
console.log("snapshot",snap.hlc,"entries",snap.manifest.size,"events after",events.length);
const m06=events.filter(e=>e.o==="g1-m06");
const by=new Map<string,Record<string,number>>();
for(const e of events){const sec=Math.floor(Number(e.hlc.split("-")[0])/1000);if(sec<1796713000||sec>1796714200)continue;const k=`${sec}|${e.o}`;const r=by.get(k)??{};r[e.operation]=(r[e.operation]??0)+1;by.set(k,r);}
for(const [k,v] of [...by].sort())console.log(new Date(Number(k.split("|")[0])*1000).toLocaleTimeString("de-CH"),k.split("|")[1],JSON.stringify(v));
