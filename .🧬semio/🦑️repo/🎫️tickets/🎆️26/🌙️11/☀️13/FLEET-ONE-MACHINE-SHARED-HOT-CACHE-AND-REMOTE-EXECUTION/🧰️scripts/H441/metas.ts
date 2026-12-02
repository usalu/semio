import {readdirSync,readFileSync,statSync} from "node:fs";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
const root="/Users/ueli/semio-wave-sp/1201/H441/clone/v1/.meta/main/ac";
const mem=()=>{Bun.gc(true);return heapStats().heapSize;};
const pooled=new Map<string,string>();const base=mem();let n=0,bytes=0;const map=new Map<string,unknown>();const keys=new Map<string,number>();
for(const shard of readdirSync(root).slice(0,12))for(const name of readdirSync(join(root,shard))){const text=readFileSync(join(root,shard,name),"utf8");bytes+=text.length;const row=JSON.parse(text);if(process.env.INTERN==='1'){const pool=(x:string)=>{let y=pooled.get(x);if(y===undefined)pooled.set(x,y=x);return y;};const d=row.declaration;if(d){if(d.toolchain)d.toolchain=pool(d.toolchain);if(d.self)d.self=pool(d.self);for(const list of [d.sources,d.externs])if(Array.isArray(list))for(const r of list){if(r.path)r.path=pool(r.path);if(r.sha256)r.sha256=pool(r.sha256);}}}map.set(shard+"/"+name,row);n++;for(const [k,v] of Object.entries(row))keys.set(k,(keys.get(k)??0)+JSON.stringify(v).length);}
const after=mem();const keep=map;const keepPool=pooled;
console.log(map.size);console.log("metas",n,"file bytes avg",(bytes/n).toFixed(0),"heap per meta",((after-base)/n).toFixed(0),"B","=> 305k metas ≈",((after-base)/n*305000/1048576).toFixed(0),"MB");
console.log(map.size,[...keys].map(([k,v])=>`${k}:${(v/n).toFixed(0)}B`).join(" "));

console.log(keep.size);
console.log(keepPool.size);
