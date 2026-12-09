import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {load} from "./wipe-recovery-load.ts";
const ROOT="/Users/ueli/Documents/semio",OUT=`${ROOT}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/recovery`;
const plan=JSON.parse(await readFile(`${OUT}/plan.json`,"utf8"));const {events}=await load();
let ok=0,lag=0;
for(const r of plan.rows.filter((r:any)=>r.cls==="skip-later-legitimate-edit")){
 const l=events.filter(e=>e.path===r.path).at(-1)!;
 const h=await readFile(`${ROOT}/${r.path}`).then(b=>createHash("sha256").update(b).digest("hex"),()=>"absent");
 if(l.operation==="put"&&h===l.sha256)ok++;else{lag++;console.log("LAG",r.path.slice(-50),l.o,l.operation,l.sha256?.slice(0,10),"disk",h.slice(0,10));}
}
console.log({ok,lag});
