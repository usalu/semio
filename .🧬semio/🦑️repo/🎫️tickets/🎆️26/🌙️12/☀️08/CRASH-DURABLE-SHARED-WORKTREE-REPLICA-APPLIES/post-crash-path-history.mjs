import {readdirSync,readFileSync,statSync,existsSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const store="S:/v1/origins",paths=process.argv.slice(2),since=Date.parse("2026-12-10T00:00:00Z"),hist=new Map(paths.map(p=>[p,[]]));
for(const origin of readdirSync(store)){const dir=join(store,origin,"segments");if(!existsSync(dir))continue;
 for(const f of readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().slice(-4)){if(statSync(join(dir,f)).mtimeMs<since)continue;
  for(const line of readFileSync(join(dir,f),"utf8").split("\n")){if(!line.startsWith("{"))continue;let e;try{e=JSON.parse(line);}catch{continue;}if(hist.has(e.path))hist.get(e.path).push([e.hlc,origin,e.operation,(e.sha256??"").slice(0,12)]);}}}
for(const p of paths){const d=readFileSync(p);const s=statSync(p);console.log(p.slice(-70),"local",createHash("sha256").update(d).digest("hex").slice(0,12),s.mtime.toISOString());for(const h of hist.get(p).sort())console.log("  ",new Date(Number(h[0].split("-")[0])).toISOString(),h.slice(1).join(" "));}
