import {load} from "./wipe-recovery-load.ts";
const {snap,events}=await load();
const t=(h:string)=>new Date(Number(h.split("-")[0])).toLocaleTimeString("de-CH")+"."+h.split("-")[0].slice(-3);
const m06=events.filter(e=>e.o==="g1-m06");
const dels=m06.filter(e=>e.operation==="delete");
console.log("m06 deletes",dels.length,t(dels[0].hlc),dels[0].hlc,t(dels.at(-1)!.hlc));
let gaps=[];for(let i=1;i<dels.length;i++){const g=Number(dels[i].hlc.split("-")[0])-Number(dels[i-1].hlc.split("-")[0]);if(g>5000)gaps.push([t(dels[i-1].hlc),t(dels[i].hlc),g]);}
console.log("gaps>5s",gaps);
const puts=m06.filter(e=>e.operation==="put"&&e.hlc>dels[0].hlc);
console.log("m06 puts after",puts.length,"base null",puts.filter(e=>e.base===null).length, "ops",[...new Set(events.map(e=>e.operation))]);
console.log(dels.slice(0,5).map(e=>e.path),dels.slice(-3).map(e=>e.path));
const top=new Map<string,number>();for(const e of dels){const k=e.path.split("/")[0];top.set(k,(top.get(k)??0)+1);}
console.log([...top].sort((a,b)=>b[1]-a[1]).slice(0,40));
const head1=dels.filter(e=>e.hlc<"1796713530000");console.log("first burst",head1.length,head1.slice(0,5).map(e=>e.path));
console.log("puts nonnull base sample",puts.filter(e=>e.base!==null).length, puts.filter(e=>e.base!==null).slice(0,3));
