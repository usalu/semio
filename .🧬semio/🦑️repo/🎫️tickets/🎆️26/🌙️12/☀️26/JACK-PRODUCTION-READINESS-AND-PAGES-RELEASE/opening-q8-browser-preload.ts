import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const generated=join(import.meta.dirname,"🗑️generated"),files=new Map<string,Uint8Array>();
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const candidate=process.env.JACK_OPENING_BROWSER_STAGE??"q8";
const candidatePin=process.env.JACK_OPENING_BROWSER_DIGEST??"2aef15651312a9aa761dbb655dd3e1040cc65945389a554fa14205afad97858a";
assert(candidate==="q8"||candidate==="q9"||candidate==="q10"||candidate==="q11");
assert.match(candidatePin,/^[a-f0-9]{64}$/u);
const base=candidate==="q11"?[
 ["r2","f95fc60259c2e03e8df74540dd57162b85cfa99b5e1a72ef39e02903e529419b"],
 ["pw2","35fadbba2c990d21c5ddc55dfffa04df771396b81d8f68c65195afa166d196b1"],
]:[
 ["pw","f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556"],
];
for(const [id,pin] of [...base,[candidate,candidatePin]]){
 const stage=join(generated,id),manifest=readFileSync(join(stage,"stage.json"));
 assert.equal(sha(manifest),pin);
 const row=JSON.parse(manifest.toString());
 for(const [path,digest] of Object.entries(row.blobs as Record<string,string>)){
  const target=resolve(path),base=row.bases[path],prior=files.get(target)??(existsSync(target)?readFileSync(target):null);
  if(id==="pw"&&base!==null&&(prior===null||sha(prior)!==base))assert.equal(sha(readFileSync(join(stage,"base",base))),base);
  else assert.equal(prior===null?null:sha(prior),base,path);
  const bytes=readFileSync(join(stage,"blob",digest));
  assert.equal(sha(bytes),digest,path);
  files.set(target,bytes);
 }
}
const filter=new RegExp("^(?:"+[...files.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u");
Bun.plugin({name:"jack-q8-exact-browser",setup(builder){
 builder.onResolve({filter:/^\./},({path,importer})=>{
  const target=resolve(dirname(importer.replace(/^jack-q8:/u,"")),path);
  if(files.has(target)&&!existsSync(target))return {path:target,namespace:"jack-q8"};
 });
 builder.onResolve({filter:/^\./,namespace:"jack-q8"},({path,importer})=>{
  const target=resolve(dirname(importer.replace(/^jack-q8:/u,"")),path);
  if(existsSync(target))return {path:target,namespace:"file"};
  if(files.has(target))return {path:target,namespace:"jack-q8"};
 });
 const load=({path}:{path:string})=>({contents:new TextDecoder().decode(files.get(path)!),loader:path.endsWith(".json")?"json" as const:"ts" as const});
 builder.onLoad({filter},load);
 builder.onLoad({filter:/./u,namespace:"jack-q8"},load);
}});
