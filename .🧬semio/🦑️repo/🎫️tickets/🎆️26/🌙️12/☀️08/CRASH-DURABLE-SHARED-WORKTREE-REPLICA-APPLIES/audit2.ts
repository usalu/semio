import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {readFileSync,writeFileSync} from "node:fs";
const a=JSON.parse(readFileSync(process.argv[2],"utf8"));
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files,queue}=tables;
const key=(p:string)=>p.normalize("NFC").replace(/\uFE0F/g,"").toLowerCase();
const need=new Set<string>(a.rows.filter((r:any)=>!r.head).map((r:any)=>key(r.p)));
const idx=new Map<string,number[]>();
for(let id=0;id<book.count;id++){if(!manifest.live(id))continue;const k=key(book.name(id));if(need.has(k)){const l=idx.get(k);if(l)l.push(id);else idx.set(k,[id]);}}
const out:any[]=[];const c:Record<string,number>={};
for(const r of a.rows){if(r.head)continue;const ids=idx.get(key(r.p));
 if(!ids){c["truly-new"]=(c["truly-new"]||0)+1;continue;}
 const id=ids[0]!,h=manifest.entryAt(id);const k=h.operation==="put"?(h.sha256===r.sha?"variant-identical":"variant-differs"):"variant-"+h.operation;c[k]=(c[k]||0)+1;
 if(k!=="variant-identical")out.push({p:r.p,fleetName:book.name(id),mtime:r.mtime,head:{op:h.operation,sha:h.sha256,hlc:h.hlc},sha:r.sha,queued:queue.hasId(id),row:files.live(id)?files.entryAt(id).hlc:null});}
writeFileSync(process.argv[3],JSON.stringify(out));console.log(JSON.stringify(c));
