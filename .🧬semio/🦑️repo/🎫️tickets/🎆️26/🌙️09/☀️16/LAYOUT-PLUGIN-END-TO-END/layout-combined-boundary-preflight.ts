import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {dirname, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createRustSourceAnalysisV1, readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root=process.cwd();
const jsonOutput=process.argv.includes("--json");
const ticket=dirname(fileURLToPath(import.meta.url));
const importScript=resolve(ticket,"layout-import-boundary-candidate.py");
const spawned=Bun.spawnSync(["repo","tools","exec","--light","python","--",importScript,"--json"],{stdout:"pipe",stderr:"pipe"});
assert.equal(spawned.exitCode,0,spawned.stderr.toString());
const line=spawned.stdout.toString().split("\n").find(x=>x.startsWith("VIRTUAL_JSON="));
assert.ok(line,"in-memory import projection");
const imported=JSON.parse(line.slice("VIRTUAL_JSON=".length)) as Record<string,string>;
const importPreimageLine=spawned.stdout.toString().split("\n").find(x=>x.startsWith("PREIMAGES_JSON="));
assert.ok(importPreimageLine,"import preimages");
const preimages=new Map<string,string|null>(Object.entries(JSON.parse(importPreimageLine.slice("PREIMAGES_JSON=".length))));
process.argv[2]="--check";
const drawing=createRequire(import.meta.url)("./page-drawing-boundary-candidate.cjs");
for(const [p,original] of drawing.originals){
 const name=resolve(root,p),digest=new Bun.CryptoHasher("sha256").update(original).digest("hex");
 if(preimages.has(name))assert.equal(preimages.get(name),digest,"projection preimage mismatch "+name);
 preimages.set(name,digest);
}
const staged=new Map<string,Buffer>([...drawing.output].map(([p,v])=>[resolve(root,p as string),Buffer.from(v as string)]));
const editor="✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const editorManifest=resolve(editor,"📦️packages/🦀️rust/Cargo.toml");
const workspace=resolve("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml");
for(const [p,v] of Object.entries(imported)){
 if(p===editorManifest||p===workspace)continue;
 assert.ok(!staged.has(p),"overlapping source change "+p); staged.set(p,Buffer.from(v));
}
function replaceOnce(p:string, before:string, after:string){
 const s=staged.get(p)!.toString(),i=s.indexOf(before);
 assert.ok(i>=0&&s.indexOf(before,i+before.length)<0,p+" guard");
 staged.set(p,Buffer.from(s.slice(0,i)+after+s.slice(i+before.length)));
}
replaceOnce(editorManifest,"[dependencies]\n",'[dependencies]\nsemio-s-artifact-layout-layout-import-work = { path = "../../🎞️reserved-import-job/⚙️work/📦️packages/🦀️rust" }\n');
const member="🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import-job/⚙️work/📦️packages/🦀️rust";
replaceOnce(workspace,"members = [",'members = [\n    "'+member+'",');
const wm=Bun.TOML.parse(staged.get(workspace)!.toString()) as any;
const em=Bun.TOML.parse(staged.get(editorManifest)!.toString()) as any;
const importManifest=resolve(editor,"🎞️reserved-import-job/⚙️work/📦️packages/🦀️rust/Cargo.toml");
const im=Bun.TOML.parse(staged.get(importManifest)!.toString()) as any;
const pm=Bun.TOML.parse(staged.get(resolve(drawing.manifest))!.toString()) as any;
assert.equal(im.package.name,"semio-s-artifact-layout-layout-import-work");
assert.equal(pm.package.name,"semio-s-artifact-layout-layout-page-drawing");
assert.ok(em.dependencies[im.package.name]&&em.dependencies[pm.package.name]);
assert.ok(wm.workspace.members.includes(member));
for(const [manifest,base] of [[im,dirname(importManifest)],[pm,dirname(resolve(drawing.manifest))]] as [any,string][])
 for(const [name,declaration] of Object.entries(manifest.dependencies) as [string,any][]){
  if(declaration.workspace)assert.ok(wm.workspace.dependencies[name],"missing workspace dependency "+name);
  if(declaration.path){const p=resolve(base,declaration.path,"Cargo.toml");assert.ok(await Bun.file(p).exists(),"missing path "+p)}
 }
const toolchain=Bun.TOML.parse(await readFile(resolve(root,"rust-toolchain.toml"),"utf8")).toolchain.channel;
const cfgRun=Bun.spawnSync(["rustup","run",toolchain,"rustc","--print","cfg","--target","wasm32-wasip2"],{stdout:"pipe",stderr:"pipe"});
assert.equal(cfgRun.exitCode,0,cfgRun.stderr.toString());
const cfg=cfgRun.stdout.toString().split("\n").filter(x=>/^(debug_assertions|panic=|target_)/.test(x)).map(x=>x.replace(/=(".*")$/u,(_,q)=>"="+JSON.parse(q)));
assert.ok(cfg.includes("target_arch=wasm32")&&cfg.includes("target_os=wasi"));
const read=async(p:string)=>{const v=staged.get(resolve(p));if(v)return v;try{return await readFile(p)}catch(e:any){if(e.code==="ENOENT")return null;throw e}};
const manifests=new Map<string,any>();
for(const m of wm.workspace.members){
 const p=resolve(dirname(workspace),m,"Cargo.toml"), contents=await read(p);
 assert.ok(contents,"missing workspace member "+p);
 const manifest=Bun.TOML.parse(contents.toString()) as any;
 assert.ok(!manifests.has(manifest.package.name),"duplicate package "+manifest.package.name);
 manifests.set(manifest.package.name,manifest);
}
const graph=new Map<string,string[]>();
for(const [name,manifest] of manifests){
 const edges:string[]=[];
 for(const [alias,spec] of Object.entries(manifest.dependencies??{}) as [string,any][]){
  const resolved=(spec.workspace&&wm.workspace.dependencies[alias]?.package)||spec.package||alias;
  if(manifests.has(resolved))edges.push(resolved);
 }
 graph.set(name,edges);
}
const visiting=new Set<string>(),visited=new Set<string>();
function visit(name:string){
 assert.ok(!visiting.has(name),"workspace normal-dependency cycle at "+name);
 if(visited.has(name))return;
 visiting.add(name); for(const next of graph.get(name)??[])visit(next); visiting.delete(name); visited.add(name);
}
for(const name of graph.keys())visit(name);
assert.ok(graph.get("semio-s-artifact-layout-layout-editor")!.includes(im.package.name));
assert.ok(graph.get("semio-s-artifact-layout-layout-editor")!.includes(pm.package.name));
console.log("normal-dependency graph",JSON.stringify({packages:graph.size,acyclic:true}));
for(const [label,entry,manifest] of [
 ["Editor",resolve(editor,"🦀️.rs"),dirname(editorManifest)],
 ["Import",resolve(editor,"🎞️reserved-import-job/⚙️work/🦀️.rs"),dirname(importManifest)],
 ["Page Drawing",resolve(drawing.root),dirname(resolve(drawing.manifest))],
 ["Commands",resolve(editor,"🎮️commands/🦀️.rs"),resolve(editor,"🎮️commands/📦️packages/🦀️rust")],
]){
 const files=await readRustSourceClosureV1([entry],root,cfg,read,{manifestDirectory:manifest,generated:()=>{}},createRustSourceAnalysisV1());
 const bytes=files.reduce((sum,f)=>sum+f.bytes,0);
 console.log(label,JSON.stringify({files:files.length,bytes,withinLimits:files.length<=32&&bytes<=262144}));
 assert.ok(files.length>0&&files.length<=32&&bytes<=262144,label+" source boundary");
}
console.log("staged manifests parsed; direct workspace and path dependencies resolved");
if(jsonOutput){
 const lockRun=Bun.spawnSync(["repo","tools","exec","--light","python","--",resolve(ticket,"layout-combined-lock-candidate.py"),"--json"],{stdout:"pipe",stderr:"pipe"});
 assert.equal(lockRun.exitCode,0,lockRun.stderr.toString());
 const lockLine=lockRun.stdout.toString().split("\n").find(x=>x.startsWith("VIRTUAL_JSON="));
 assert.ok(lockLine,"in-memory lock projection");
 const lockPreimageLine=lockRun.stdout.toString().split("\n").find(x=>x.startsWith("PREIMAGES_JSON="));
 assert.ok(lockPreimageLine,"lock preimages");
 for(const [p,hash] of Object.entries(JSON.parse(lockPreimageLine.slice("PREIMAGES_JSON=".length)) as Record<string,string>))preimages.set(p,hash);
 for(const [p,v] of Object.entries(JSON.parse(lockLine.slice("VIRTUAL_JSON=".length)) as Record<string,string>)){
  assert.ok(!staged.has(p),"overlapping lock change "+p); staged.set(p,Buffer.from(v));
 }
 const paths=[];
 for(const [p,contents] of staged){
  let observed:string|null=null;
  try{const old=await readFile(p);observed=new Bun.CryptoHasher("sha256").update(old).digest("hex")}
  catch(e:any){if(e.code!=="ENOENT")throw e}
  const expected=preimages.get(p)??null;
  assert.equal(observed,expected,"concurrent change or occupied destination "+p);
  paths.push({path:p,preimageSha256:expected,sha256:new Bun.CryptoHasher("sha256").update(contents).digest("hex"),content:contents.toString()});
 }
 console.log("COMBINED_JSON="+JSON.stringify({version:1,paths}));
}
