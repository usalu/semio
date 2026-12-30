import assert from "node:assert/strict";
import { requireCurrentLockRecovery } from "./current-lock-recovery";
import { requireFrameworkNativeEvidenceRecord, verifyFrameworkLiveEvidence } from "./framework-live-evidence.mjs";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";

const generated=join(import.meta.dirname,"🗑️generated"), stages=["lv","lz","nr","md","mv"];
const [command="--plan", cancellationRun, editorRun, lockRun, ...extra] = process.argv.slice(2);
const group=command==="--prepare-check"?"nt":"mb", out=join(generated,group);
assert(extra.length===0 && (command==="--write" ? cancellationRun&&editorRun&&lockRun : cancellationRun===undefined&&editorRun===undefined&&lockRun===undefined));
assert(command==="--plan"||command==="--write"||command==="--snapshot"||command==="--prepare-check");
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const physical=async(path:string)=>{try{
 assert((await lstat(path)).isFile(),path);
 return await readFile(path);
}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}};
const source=new Map<string,string>(), checks=new Map<string,string|null>(), candidates=new Map<string,Buffer|null>(), bases:Record<string,string>={}, manifests:Record<string,string>={};
const stagePins=join(import.meta.dirname,"jack-current-source-pins-v4.json");
const overlapReceipt = await readFile(join(generated,"mv-receipt.json"));
assert.equal(digest(overlapReceipt),"48bff8c5962d93fd4ef206e344099b2783246fbc99e4465c44948f60d6e7a4c9");
const retainedLive = Object.entries(JSON.parse(overlapReceipt.toString("utf8")).omittedLive);
const fileList=async(dir:string)=>(await readdir(dir,{recursive:true,withFileTypes:true}))
 .filter(row=>!row.isDirectory()).map(row=>{assert(row.isFile(),row.name);return join(row.parentPath,row.name);});

const approved=new Map<string,readonly [string,string]>([
["🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧪️tests/local-site.test.ts",["3df9ca23f110bb1a3f5e66da2a670a1aff5be811a195ed1f441434b0d4fb7fc9","43ffd2bb2de9cf22ee9711080078677cae7c1133a4138d2fd8dc3c9332a850fe"]],
["✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp/📦️packages/🦀️rust/📜️script.ts",["0565fb3ba6b125c2bb0a23604239c46b743b7d771746c286de25ce93eb145f24","70f40f8e4594bbca5a36b54028234d8445399ab06fae59ab8b0d40768414e838"]],
]);
const used=new Set<string>();
for(const id of stages){
 const stage=join(generated,id), tree=join(stage,"tree"), manifest=join(stage,"stage.json");
 const encoded=await readFile(manifest);
 const meta=JSON.parse(encoded.toString("utf8"));
 assert.equal(meta.version,1);assert.equal(meta.id,id);
 manifests[id]=digest(encoded);source.set(manifest,manifests[id]);
 for(const file of await fileList(tree)){
  const rel=relative(tree,file).split(sep).join("/");
  const buffer=await readFile(file), hash=digest(buffer);
  if(candidates.has(rel)){
   const first=candidates.get(rel);
   assert(id==="mv"&&first&&!used.has(rel),"Overlapping staged owner: "+rel);
   assert.deepEqual([digest(first),hash],approved.get(rel),rel);
   assert.equal(meta.bases[rel]??null,checks.get(rel),rel);
   used.add(rel);
  }
  source.set(file,hash);candidates.set(rel,buffer);
 }
 for(const rel of meta.deletes){
  assert(!candidates.has(rel),"Overlapping staged deletion: "+rel);
  candidates.set(rel,null);
 }
 for(const rel of [...candidates.keys()].filter(file=>!checks.has(file))){
  const live=await physical(rel), expected=meta.bases[rel]??null, actual=live&&digest(live);
  const planned=candidates.get(rel)??null;
  assert(actual===expected||actual===(planned&&digest(planned)),"Current source differs from the stage base: "+rel);
  checks.set(rel,actual);
  if(actual!==null)bases[rel]=actual;
 }
 for(const rel of Object.keys(meta.bases))assert(candidates.has(rel),"Unknown base: "+rel);
}
assert.equal(used.size,approved.size);
const pending=[...candidates].filter(([path,bytes])=>checks.get(path)!==(bytes&&digest(bytes)));
const targets=[join(out,"stage.json"),...pending.flatMap(([path,bytes])=>[
 ...(bytes?[join(out,"tree",path)]:[]),...(bases[path]?[join(out,"base",bases[path])]:[]),
])];
assert(targets.every(path=>path.length<=256),"At least one staged path exceeds 256 characters");
const verify=async()=>{
 for(const [path,sha] of source)assert.equal(digest(await readFile(path)),sha,path);
 for(const [path,sha] of checks){const live=await physical(path);assert.equal(live&&digest(live),sha,path);}
 for(const [path,sha] of retainedLive){const live=await physical(path);assert.equal(live&&digest(live),sha,path);}
};
await verify();
const receipt={stage:group,manifests,writes:pending.filter(([,body])=>body).length,deletes:pending.filter(([,body])=>body===null).map(([file])=>file),alreadyLive:candidates.size-pending.length,maximum:Math.max(...targets.map(path=>path.length))};
const authored=Object.fromEntries([...source].filter(([path])=>!path.startsWith(join(generated,"lz")+sep)).map(([path,sha])=>[relative(generated,path),sha]).sort(([x],[y])=>x.localeCompare(y,"en")));
if(command==="--snapshot"){
 await verify();
 await writeFile(stagePins,JSON.stringify(authored,null,2)+"\n",{flag:"wx"});
}
if(command==="--write"){
 const pinBytes=await readFile(stagePins);
 assert.equal(digest(pinBytes),"bf90dcfc847a9c1eeb81c8b3691422c2f8cd00385c3a3967deb204b1a2707b20");
 assert.deepEqual(authored,JSON.parse(pinBytes.toString("utf8")));
 await requireCurrentLockRecovery(process.cwd(),import.meta.dirname,lockRun!);
 const basePreview=join(generated,"lx","tree"),lockedPreview=join(generated,"lz","tree");
 const copied=await fileList(basePreview);
 assert.equal(copied.length,22);
 const original=new Set(copied.map(path=>relative(basePreview,path)));
 for(const path of original)assert((await readFile(join(basePreview,path))).equals(await readFile(join(lockedPreview,path))),"Preview source changed: "+path);
 for(const file of await fileList(lockedPreview)){
  const path=relative(lockedPreview,file);
  assert(original.has(path)||file.endsWith("/Cargo.lock"),"Unexpected lock owner output: "+path);
 }
 const frameworkLock="🧰️framework/Cargo.lock";
 const jackLock="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock";
 const liveLocks={[frameworkLock]:digest(await readFile(frameworkLock)),"Cargo.lock":digest(await readFile("Cargo.lock"))};
 if(candidates.has(frameworkLock))assert.equal(digest(candidates.get(frameworkLock)!),liveLocks[frameworkLock]);
 assert(candidates.get(jackLock),"Rebuilt Jack lock must be in the changeset");
 const gates=[
  ["lv","20261229T115223100Z-51067-8pfk02"],
  ["lz",lockRun!],
  ["nr",cancellationRun!],
  ["md",editorRun!],
 ];
 for(const [label,id] of gates){
  assert.match(id,/^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u);
  const run=JSON.parse(await readFile(join(".cache","f","runs",id,"run.json"),"utf8"));
  assert.equal(run.id,id);
  assert.equal(run.state,"finished",label);assert.equal(run.exitCode,0,label);
  const scoped=relative(process.cwd(),import.meta.dirname);
  const recorded=(value:string)=>new TextDecoder().decode(Buffer.from(value).subarray(0,200),{stream:true});
  if(label==="md"){
   const expected="repo stage cargo "+join(scoped,"🗑️generated","md")+" --store=isolated -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-framework-editor -p semio-framework-canvas --lib --jobs 1";
   assert.equal(run.command,recorded(expected),label);
  }
  if(label==="nr"){
   const prefix="repo tools exec --light node -- "+join(scoped,"cancellation-c10-native-runner.mjs")+" --stage=nr --current-lock-cut";
   const log=await readFile(join(".cache","f","runs",id,"output.log"),"utf8");
   const checked=log.split("\n").some(line=>line.startsWith('{"stage":"nr","liveEvidence":'));
   assert.equal(run.command,recorded(prefix+(checked?" --verified-live-lock --run":" --run")),label);
   if(checked){
    const evidence=await verifyFrameworkLiveEvidence(process.cwd(),import.meta.dirname,liveLocks);
    requireFrameworkNativeEvidenceRecord(log,evidence);
   }else{
    const framework=JSON.parse((await readFile(join(generated,"nu-framework-landed.json"))).toString("utf8"));
    assert.equal(framework.schema,"semio.jack.framework-lock-stage/v1");
    assert.equal(framework.landed,true);
    assert.equal(framework.candidate,liveLocks[frameworkLock]);
   }
   const lines=log.split("\n").filter(line=>line.startsWith('{"stage":"nr","nativeSourceCut":'));
   assert.equal(lines.length,1,"Expected one tested Cargo lock cut");
   const native=JSON.parse(lines[0]!);
   assert.deepEqual(native.nativeSourceCut,{manifest:"9ad85bb6f0b019d9df04f356acd0ce543e68b28c477a5a4e14aea818fc34af09",receipt:"5afc5cac9bfc8b9fd2c9a002cd7e0845964010751d45b303711fff1ecb20d996"});
   assert.deepEqual(native.tests,["scoped_lease_cancellation_reaches_exact_worker_without_poisoning_sibling","plugin_builder_contract_tests_5::mounted_cancellation_laws::mounted_cancelled_lease_delivers_its_physical_receipt_and_restores_caller"]);
   const cut=native.liveLockCut;
   assert.deepEqual(cut,liveLocks);
  }
 }
}
if(command==="--write"||command==="--prepare-check"){
 await mkdir(out);
 try{
  const kept=new Set<string>();
  for(const [path,bytes] of pending){
   if(bases[path]&&!kept.has(bases[path])){
    const base=await readFile(path);
    assert.equal(digest(base),bases[path],path);
    const saved=join(out,"base",bases[path]);
    await mkdir(dirname(saved),{recursive:true});
    await writeFile(saved,base,{flag:"wx"});
    kept.add(bases[path]);
   }
   if(bytes){
    const target=join(out,"tree",path);
    await mkdir(dirname(target),{recursive:true});
    await writeFile(target,bytes,{flag:"wx"});
    assert((await readFile(target)).equals(bytes),path);
   }
  }
  await verify();
  const definition={version:1,id:group,lane:"agent",title:"Land current Jack preview, site, cancellation, and editor source owners",bases:Object.fromEntries(pending.filter(([path])=>bases[path]).map(([path])=>[path,bases[path]])),deletes:receipt.deletes};
  await writeFile(join(out,"stage.json"),JSON.stringify(definition,null,2)+"\n",{flag:"wx"});
 }catch(error){await rm(out,{recursive:true,force:true});throw error;}
}
console.log(JSON.stringify(receipt));
