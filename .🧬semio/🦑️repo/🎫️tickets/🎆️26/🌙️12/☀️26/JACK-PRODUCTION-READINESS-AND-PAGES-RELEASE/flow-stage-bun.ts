import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,existsSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const root=process.cwd(),stage=join(import.meta.dirname,"🗑️generated","q2"),manifest=readFileSync(join(stage,"stage.json"));
const hash=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(manifest),"8ad1b169eb6c6a276fc6ea444fffdf2b6890d08665e73e41eb81a4d6d451cd0a");
const data=JSON.parse(manifest.toString()) as {bases:Record<string,string|null>;blobs:Record<string,string>},entries=new Map<string,string>();
for(const [path,digest] of Object.entries(data.blobs)){
 const name=resolve(root,path),base=data.bases[path],live=existsSync(name)?hash(readFileSync(name)):null;assert.equal(live,base,name);
 const bytes=readFileSync(join(stage,"blob",digest));assert.equal(hash(bytes),digest,name);entries.set(name,bytes.toString());
}
assert.equal(entries.size,10);
Bun.plugin({name:"flow-compact-stage-postimages",setup(builder){
 builder.onResolve({filter:/^\./},args=>{const target=resolve(dirname(args.importer),args.path);if(entries.has(target)&&!existsSync(target))return {path:target,namespace:"flowstage"}});
 const filter=new RegExp("^(?:"+[...entries.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u");
 builder.onLoad({filter},({path})=>{const contents=entries.get(path);assert(contents!==undefined,path);if(path.endsWith(".json"))return {loader:"object",exports:{default:JSON.parse(contents)}};return {contents,loader:"ts"}});
 builder.onLoad({filter:/.*/,namespace:"flowstage"},({path})=>{const contents=entries.get(path);assert(contents!==undefined,path);if(path.endsWith(".json"))return {loader:"object",exports:{default:JSON.parse(contents)}};return {contents,loader:"ts"}});
}});
