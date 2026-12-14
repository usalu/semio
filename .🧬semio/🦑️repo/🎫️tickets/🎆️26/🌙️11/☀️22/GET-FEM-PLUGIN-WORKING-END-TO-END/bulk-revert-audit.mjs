/** 🕵️ Classifies every replica event in a time window per path: a put whose base is not the path's previous head republished stale content over newer work. Prints JSON rows with the displaced head and whether its blob is still on the store.
 * Usage: node bulk-revert-audit.mjs <paths-file> <from-iso> <to-iso> [store=S:/v1]
 */
import {readdirSync,readFileSync,statSync,existsSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const [pathsFile,fromIso,toIso,store="S:/v1"]=process.argv.slice(2);
const from=Date.parse(fromIso),to=Date.parse(toIso),since=from-36*3600e3;
const paths=new Set(readFileSync(pathsFile,"utf8").split("\n").map(l=>l.trim()).filter(Boolean));
const hist=new Map([...paths].map(p=>[p,[]]));
for(const origin of readdirSync(join(store,"origins"))){const dir=join(store,"origins",origin,"segments");if(!existsSync(dir))continue;
 for(const f of readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().reverse()){if(statSync(join(dir,f)).mtimeMs<since)break;
  for(const line of readFileSync(join(dir,f),"utf8").split("\n")){if(!line.startsWith("{"))continue;let e;try{e=JSON.parse(line);}catch{continue;}if(hist.has(e.path))hist.get(e.path).push({t:Number(e.hlc.split("-")[0]),hlc:e.hlc,origin,op:e.operation,sha:e.sha256??null,base:e.base??null});}}}
const blob=sha=>sha&&existsSync(join(store,"blobs",sha.slice(0,2),sha));
for(const p of paths){const ev=hist.get(p).sort((a,b)=>a.hlc<b.hlc?-1:1);
 const local=existsSync("C:/semio/"+p)?createHash("sha256").update(readFileSync("C:/semio/"+p)).digest("hex"):null;
 const i=ev.findIndex(e=>e.t>=from&&e.t<=to);if(i<0){console.log(JSON.stringify({path:p,verdict:"no-window-event",local}));continue;}
 const w=ev[i],prev=ev.slice(0,i).reverse().find(e=>e.op==="put")??null,after=ev.slice(i+1);
 const verdict=!prev?"first-put":w.base===prev.sha?"edit":ev.slice(0,i).some(e=>e.sha===w.sha)?"stale-republish":"divergent";
 console.log(JSON.stringify({path:p,verdict,window:{hlc:w.hlc,sha:w.sha,base:w.base},previous:prev&&{hlc:prev.hlc,sha:prev.sha,blob:blob(prev.sha)},later:after.map(e=>e.hlc+" "+e.op+" "+(e.sha??"").slice(0,8)),local:local===w.sha?"window":local===prev?.sha?"previous":local}));}
