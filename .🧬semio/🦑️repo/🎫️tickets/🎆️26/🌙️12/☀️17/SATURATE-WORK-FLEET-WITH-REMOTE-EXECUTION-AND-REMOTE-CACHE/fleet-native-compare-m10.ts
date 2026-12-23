import {existsSync,readFileSync,statSync,writeFileSync,readdirSync} from "node:fs";
import {createHash} from "node:crypto";
const out=process.argv[2]!;
const roots=["✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing","✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"];
const call=(verb:string,input:unknown)=>{const r=Bun.spawnSync(["repo","fleet","mesh","call","g1-m10",verb,"--input=-","--json"],{stdin:Buffer.from(JSON.stringify(input)),stderr:"pipe",maxBuffer:1<<28});const line=r.stdout.toString().split("\n").find(l=>l.startsWith("{"));if(!line)throw new Error(`${verb}: ${r.exitCode} ${r.stderr.toString().slice(-500)}`);const j=JSON.parse(line);if(!j.ok)throw new Error(line.slice(0,800));return j.result;};
const files:{path:string,size:number,mtime:number}[]=[];const dirs=[...roots];
while(dirs.length){const res=call("listing",{dirs:dirs.splice(0,32)});for(const row of res.rows)for(const [name,kind,size,mtime] of row.entries){const p=`${row.dir}/${name}`;if(kind==="d"){if(!["node_modules","target",".cache","🗑️generated"].includes(name))dirs.push(p);}else if(kind==="f"&&/(\.rs|Cargo\.toml)$/.test(name))files.push({path:p,size,mtime});}dirs.push(...res.rest);if(res.truncated.length)throw new Error("truncated "+JSON.stringify(res.truncated).slice(0,300));}
let todo=files.map(f=>f.path);const rows:any[]=[];
while(todo.length){const res=call("read",{paths:todo.splice(0,64)});for(const row of res.rows){const live=existsSync(row.path)?createHash("sha256").update(readFileSync(row.path)).digest("hex"):null;if(!row.sha256){rows.push({path:row.path,state:"refused",row});continue;}if(live!==row.sha256)rows.push({path:row.path,state:live===null?"missing-live":"differs",m10:row.mtimeMs,liveMs:live===null?null:statSync(row.path).mtimeMs});}todo.push(...(res.rest??[]));}
const listed=new Set(files.map(f=>f.path));const walk=(d:string):string[]=>readdirSync(d,{withFileTypes:true}).flatMap(e=>["node_modules","target",".cache","🗑️generated"].includes(e.name)?[]:e.isDirectory()?walk(`${d}/${e.name}`):/(\.rs|Cargo\.toml)$/.test(e.name)?[`${d}/${e.name}`]:[]);
for(const r of roots)for(const p of walk(r))if(!listed.has(p))rows.push({path:p,state:"live-only",liveMs:statSync(p).mtimeMs});
writeFileSync(out,JSON.stringify(rows,null,1));
console.log("m10 files",files.length,"different",rows.length);
const stamp=(m:number)=>m?new Date(m).toISOString().slice(5,19):"-";
for(const r of rows)console.log(r.state,r.state==="differs"?(r.m10>r.liveMs?"m10-newer":"live-newer"):"",stamp(r.m10),stamp(r.liveMs),r.path.replace("✏️s/🔌️plugins/",""));
