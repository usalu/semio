import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {load} from "./wipe-recovery-load.ts";
const ROOT="/Users/ueli/Documents/semio",LANE="/Users/ueli/.lv/o/3f08/s/repo-2";
const h=(f:string)=>{try{return createHash("sha256").update(readFileSync(f)).digest("hex").slice(0,10);}catch{return "absent";}};
const plan=JSON.parse(readFileSync(`${ROOT}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/recovery/plan.json`,"utf8"));
const {snap,events}=await load();
for(const r of plan.rows.filter((r:any)=>r.cls==="skip-later-legitimate-edit")){
 console.log("\n"+r.path.slice(-70),"pre",r.pre.sha256?.slice(0,10),r.pre.hlc,"cur",h(`${ROOT}/${r.path}`),"lane",h(`${LANE}/${r.path}`));
 for(const e of events.filter(e=>e.path===r.path&&e.hlc>"1796713400000"))console.log("  ",new Date(Number(e.hlc.split("-")[0])).toLocaleTimeString("de-CH"),e.hlc,e.operation,e.sha256?.slice(0,10),"base",e.base?.slice(0,10));
}
const o=plan.rows.filter((r:any)=>r.cls==="restore-absent-outside-burst");
let inLane=0;for(const r of o)if(h(`${LANE}/${r.path}`)!=="absent")inLane++;console.log("outside-burst absent also in lane:",inLane,"of",o.length);
