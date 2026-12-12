import {openReplicaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {materialise} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts";
import {looseWitnessOfV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪨️loose-drain/🟦️.ts";
const replica=await openReplicaV1({worktree:"C:/t/rpb/wt",storeRoot:"S:\\",originId:"g1-m05",groupId:"g1",lock:false,watch:false},()=>{});
const {book,queue,manifest}=replica;
let s=performance.now();const w=await looseWitnessOfV1(replica);console.log("witness ms",Math.round(performance.now()-s),"stems",w.stems.length,"objects",w.objects);
const ids=[...queue.snapshot()].filter(id=>{const p=book.name(id);return p.startsWith(".git/objects/")&&p.length===54&&manifest.operationAt(id)==="put";});
const pick=Array.from({length:Number(process.env.N??30)},()=>ids[Math.floor(Math.random()*ids.length)]!);
const out:Record<string,{n:number;ms:number}>={};
for(const id of pick){const p=book.name(id);s=performance.now();const o=await materialise(replica,p,manifest.entryAt(id),false);const d=performance.now()-s;const k=String(o);(out[k]??={n:0,ms:0});out[k].n++;out[k].ms+=d;console.log(o,Math.round(d),p.slice(0,20));}
console.log(JSON.stringify(out));process.exit(0);
