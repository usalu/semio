import {createHash} from "node:crypto";
import {lstat,readFile} from "node:fs/promises";
import {load} from "./wipe-recovery-load.ts";
const ROOT="/Users/ueli/Documents/semio",OUT=`${ROOT}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/recovery`;
const plan=JSON.parse(await readFile(`${OUT}/plan.json`,"utf8"));
const {events}=await load();
for(const r of plan.rows.filter((r:any)=>r.cls.startsWith("restore-"))){
 const f=`${ROOT}/${r.path}`,s=await lstat(f).catch(()=>undefined);
 const h=s?createHash("sha256").update(await readFile(f)).digest("hex"):"absent";
 const mine=events.filter(e=>e.path===r.path&&e.o==="g1-m06"&&e.hlc>"1796714039083").map(e=>`${e.operation}:${e.sha256?.slice(0,10)}:${e.hlc}`);
 console.log(h===r.pre.sha256?"OK ":"BAD",r.path.slice(-50),"mode",s&&(s.mode&0o777).toString(8),"published after:",mine.join(",")||"none yet");
}
