import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,rename,writeFile} from "node:fs/promises";
import {isAbsolute,join,relative,resolve,sep} from "node:path";

type Delta=Readonly<{path:string;base:string|null;after:string}>;
type Stage={id:string;title:string;bases:Record<string,string|null>;blobs:Record<string,string>;deletes:string[]};
const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated");
const hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const [mode,bridge,bridgeHash,...extra]=process.argv.slice(2);
assert(mode&&["--check","--write","--check-next","--write-next","--check-terminal","--write-terminal"].includes(mode));
const terminal=mode.endsWith("-terminal"),next=terminal||mode.endsWith("-next");
const priorId=next?"q8":"q7",id=terminal?"q10":next?"q9":"q8";
const prior=join(generated,priorId),scratch=join(generated,id+"-assembly"),target=join(generated,id);
const digest=/^[a-f0-9]{64}$/u;
const priorBytes=await readFile(join(prior,"stage.json"));
assert.equal(hash(priorBytes),next?"2aef15651312a9aa761dbb655dd3e1040cc65945389a554fa14205afad97858a":"450b283c64baee5db7acef8202ffe9ab01955b7f4f0a98396c753bf4663f4ab5");
const stage=JSON.parse(priorBytes.toString("utf8")) as Stage;
assert.equal(stage.id,priorId);
assert.deepEqual(stage.deletes,[]);
const transition=new Set<string>(),post=new Map<string,Uint8Array>(),base=new Map<string,Uint8Array>();
const physical=async(path:string)=>{const entry=await lstat(path);assert(entry.isFile()&&!entry.isSymbolicLink(),path);return readFile(path)};
for(const digest of new Set(Object.values(stage.blobs)))post.set(digest,await physical(join(prior,"blob",digest)));
for(const digest of new Set(Object.values(stage.bases)))if(digest!==null)base.set(digest,await physical(join(prior,"base",digest)));

async function add(row:Delta,bytes:Uint8Array){
 const current=resolve(root,row.path);
 assert(row.path&&current.length<=256&&!isAbsolute(row.path)&&relative(root,current).split(sep).join("/")===row.path,row.path);
 transition.add(row.path);
 assert.match(row.after,digest);
 assert.equal(hash(bytes),row.after,row.path);
 if(Object.hasOwn(stage.blobs,row.path))assert.equal(stage.blobs[row.path],row.base,row.path);
 else{
  const prior=await physical(current).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT")return null;throw error});
  assert.equal(prior===null?null:hash(prior),row.base,row.path);
  if(prior!==null&&row.base!==null)base.set(row.base,prior);
  stage.bases[row.path]=row.base;
 }
 post.set(row.after,bytes);
 stage.blobs[row.path]=row.after;
}

async function applyOverlay(name:string,pin?:string){
 assert(/^q(?:[89]|10)-[a-z][a-z0-9-]+$/u.test(name));
 const overlay=join(generated,name),bytes=await physical(join(overlay,"manifest.json"));
 if(pin!==undefined)assert.equal(hash(bytes),pin,name);
 const manifest=JSON.parse(bytes.toString("utf8"));
 assert(Array.isArray(manifest.entries)&&manifest.entries.length>0,name);
 assert.equal(new Set(manifest.entries.map((row:Delta)=>row.path)).size,manifest.entries.length,name);
 for(const row of manifest.entries){
  assert.match(row.after,digest);
  await add(row,await physical(join(overlay,"blob",row.after)));
 }
}
const product="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization";
const sources=[
 [product+"/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts","opening-source-worker.ts","19a3aafb83952d683c3ea252e99f7844b4d6c5296da97895696db5cee967a6e1","b6e93ca1d28be539cd740e58befc16e2544b5b5bb5b304a59635f60396ef9cd6"],
 [product+"/🌉️component-bridge-source/🟦️.ts","opening-source-bridge.ts","2fbd4b84aa1c0cc8a905b97032e1315f489344d9e0a1d66c685d2c1d25ccf044","81b939b0d7018eef39b393fddc4c75879afb0f7510f8c7fda234a50569a7040d"],
] as const;
if(next){
 await applyOverlay("q8-identity","90f57b15a6de3b0291ce8f882fb5947efb7facf5813bade255ee61870a886b2b");
 await applyOverlay("q8-source-runtime","13ab42127aea4b369536b93cc3b328f70e344678a9c8738ee2d60d62012482de");
 await applyOverlay("q8-vm","5a67b897e3f80f03e0cce06ae0112ba4e1fd5e8e95785509e05467cd28b03d97");
 const overlays=[bridge,bridgeHash,...extra];
 assert(overlays.length>=(terminal?4:3),"Provide the exact successor fixture and custody manifests");
 const applied=new Set<string>();
 for(const argument of overlays){
  assert(argument);
  const [name,pin,...rest]=argument.split("=");
  assert(name&&pin&&digest.test(pin)&&rest.length===0,argument);
  assert(!applied.has(name),name);
  applied.add(name);
  await applyOverlay(name,pin);
 }
}else{
 assert(bridge&&/^q8-bridge[0-9]+$/u.test(bridge)&&bridgeHash&&digest.test(bridgeHash)&&extra.length===0);
 await applyOverlay("q8-worker","dd99070215d22864f3c077948beeafd90176071f2aa6b88121f83b7c7559e0fd");
 await applyOverlay(bridge,bridgeHash);
 await applyOverlay("q8-jco3");
 for(const [path,file,base,after] of sources)await add({path,base,after},await physical(join(generated,file)));
}
stage.id=id;
stage.title=terminal?"Preserve Original custody until terminal actor closure is proved":next?"Bind browser activation and close to the exact acquired Original":"Construct the exact Original in the trusted worker before handing it to the bridge";
const data=JSON.stringify(stage,null,2)+"\n";
for(const [kind,digests,bytes] of [["base",Object.values(stage.bases),base],["blob",Object.values(stage.blobs),post]] as const){
 for(const digest of new Set(digests))if(digest!==null)assert.equal(hash(bytes.get(digest)!),digest);
}
console.log(JSON.stringify({stage:stage.id,manifest:hash(data),writes:Object.keys(stage.blobs).length,changes:[...transition]}));
if(mode.startsWith("--write")){
 await mkdir(scratch,{mode:0o700});
 for(const [kind,digests,bytes] of [["base",Object.values(stage.bases),base],["blob",Object.values(stage.blobs),post]] as const){
  await mkdir(join(scratch,kind),{mode:0o700});
  for(const digest of new Set(digests))if(digest!==null)await writeFile(join(scratch,kind,digest),bytes.get(digest)!,{flag:"wx",mode:0o644});
 }
 await writeFile(join(scratch,"stage.json"),data,{flag:"wx",mode:0o644});
 await rename(scratch,target);
}
