import {readFileSync,existsSync} from "node:fs";
import {execFileSync} from "node:child_process";
import {dirname,join,resolve,normalize} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),start=process.argv[2]??"🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust",kinds=(process.argv[3]??"library,bin").split(",");
const sourceDir=readdirFind(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source"));
function readdirFind(dir){return join(dir,"🟦️.ts");}
const {readRustSourceClosureV1,createRustSourceAnalysisV1}=await import(pathToFileURL(sourceDir).href);
const policy=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary;
const toml=await import("node:module").then(m=>null);
const run=(c,a)=>execFileSync(c,a,{encoding:"utf8",maxBuffer:1<<28});
const meta=JSON.parse(run("cargo",["metadata","--format-version=1","--offline","--no-deps"]));
const pkgs=new Map(meta.packages.map(p=>[p.name,p]));
const byManifest=new Map(meta.packages.map(p=>[normalize(p.manifest_path),p]));
const host=n=>run("rustc",["--print","cfg",...n]).trim().split("\n").map(l=>l.replace(/=(".*")$/u,(_,q)=>"="+JSON.parse(q)));
const cfgs={normal:host([]),test:host(["--test"])};
const closure=new Set,todo=[normalize(join(root,start,"Cargo.toml"))];
while(todo.length){const m=todo.pop(),p=byManifest.get(m);if(!p||closure.has(p.name))continue;closure.add(p.name);for(const d of p.dependencies)if(d.path&&d.kind!=="dev")todo.push(normalize(join(d.path,"Cargo.toml")));}
const features=p=>{const out=new Set,add=f=>{if(out.has(f))return;out.add(f);for(const x of p.features[f]??[])if(!x.includes(":")&&!x.includes("/"))add(x);};add("default");out.delete("default");return[...out].filter(f=>f in p.features).map(f=>"feature="+f);};
const rows=[];
for(const name of closure){const p=pkgs.get(name);
 for(const t of p.targets){const k=t.kind[0],kind=k==="lib"||k==="rlib"||k==="proc-macro"?"library":k==="bin"?"bin":k==="custom-build"?"build":k==="test"||t.test&&0?"test":null;if(!kinds.includes(kind))continue;
  const lim={maxSourceFiles:policy.maxSourceFiles,maxSourceBytes:policy.maxSourceBytes,maxActiveLines:policy.maxActiveLines,...(policy.unitLimits??[]).find(r=>r.packageName===name&&r.kind===kind)};
  const cfg=[...cfgs[kind==="test"?"test":"normal"],...features(p)];
  const generated=new Map,read=async f=>existsSync(f)?new Uint8Array(readFileSync(f)):null;
  try{const inputs=await readRustSourceClosureV1([t.src_path],root,cfg,read,{manifestDirectory:dirname(p.manifest_path),generated:()=>undefined,compilerGenerated:(path,rs)=>generated.set(path,rs||generated.get(path)===true)},createRustSourceAnalysisV1());
   const files=inputs.length+generated.size,bytes=inputs.reduce((s,i)=>s+i.bytes,0),lines=inputs.reduce((s,i)=>s+i.activeLines,0);
   if(process.env.DETAIL===name)for(const i of [...inputs].sort((a,b)=>b.bytes-a.bytes))console.log("  ",i.bytes,i.activeLines,i.kind,i.path);
   rows.push({name,target:t.name,kind,files,bytes,lines,lim,over:files>lim.maxSourceFiles||bytes>lim.maxSourceBytes||lines>lim.maxActiveLines,near:files>=lim.maxSourceFiles*.9||bytes>=lim.maxSourceBytes*.9||lines>=lim.maxActiveLines*.9});
  }catch(e){rows.push({name,target:t.name,kind,error:String(e.message??e).slice(0,160)});}}}
let over=0;
for(const r of rows.sort((a,b)=>(b.bytes??0)-(a.bytes??0))){if(r.error){console.log("ERR ",r.name,r.kind,r.error);continue;}
 const tag=r.over?"OVER":r.near?"near":process.env.ALL&&new RegExp(process.env.ALL).test(r.name)?"ok  ":null;if(!tag)continue;if(r.over)over++;
 console.log(tag,r.kind.padEnd(7),`${r.files}/${r.lim.maxSourceFiles} files ${r.bytes}/${r.lim.maxSourceBytes} bytes ${r.lines}/${r.lim.maxActiveLines} lines`,r.name,r.target);}
console.log(rows.length,"units in the closure of",start,"; over:",over);
