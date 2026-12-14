/** 🧭 Lists every put one origin made in a time window and classifies it against the path's previous fleet head: `revert` (content an older event of the path already had, over a newer head, whatever its base), `edit` (base = head), `divergent` (new content on a stale base), `same` (head unchanged).
 * Usage: node origin-republish-audit.mjs <origin> <from-iso> <to-iso> [store=S:/v1]
 */
import {readdirSync,readFileSync,statSync,existsSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const [who,fromIso,toIso,store="S:/v1"]=process.argv.slice(2);
const from=Date.parse(fromIso),to=Date.parse(toIso),since=from-4*86400e3;
const hist=new Map();
for(const origin of readdirSync(join(store,"origins"))){const dir=join(store,"origins",origin,"segments");if(!existsSync(dir))continue;
 for(const f of readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().reverse()){if(statSync(join(dir,f)).mtimeMs<since)break;
  for(const line of readFileSync(join(dir,f),"utf8").split("\n")){if(!line.startsWith("{"))continue;let e;try{e=JSON.parse(line);}catch{continue;}
   (hist.get(e.path)??hist.set(e.path,[]).get(e.path)).push({t:Number(e.hlc.split("-")[0]),hlc:e.hlc,origin,op:e.operation,sha:e.sha256??null,base:e.base??null});}}}
const blob=sha=>!!sha&&existsSync(join(store,"blobs",sha.slice(0,2),sha));
for(const [p,ev] of hist){ev.sort((a,b)=>a.hlc<b.hlc?-1:1);
 ev.forEach((w,i)=>{if(w.origin!==who||w.t<from||w.t>to||w.op!=="put")return;
  const prev=ev.slice(0,i).reverse().find(e=>e.op==="put"||e.op==="delete")??null,after=ev.slice(i+1);
  const older=ev.slice(0,i).find(e=>e.sha===w.sha);const verdict=!prev?"first-put":prev.sha===w.sha?"same":older?"revert":w.base===prev.sha?"edit":"divergent";
  const local=existsSync("C:/semio/"+p)?createHash("sha256").update(readFileSync("C:/semio/"+p)).digest("hex"):null;
  console.log(JSON.stringify({path:p,verdict,window:{hlc:w.hlc,sha:w.sha,base:w.base},reverted_to:older?.hlc??null,previous:prev&&{hlc:prev.hlc,origin:prev.origin,op:prev.op,sha:prev.sha,blob:blob(prev.sha)},later:after.map(e=>`${e.hlc} ${e.op} ${(e.sha??"").slice(0,12)}`),local:local===w.sha?"window":local===prev?.sha?"previous":local&&local.slice(0,12)}));});}
