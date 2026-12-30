import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),entries=new Map<string,string>(),hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
for(const [id,pin] of [["pw","f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556"],["q3","fb83cdd4ba34bd376c882a9e4e219ccd911d941fbf93f6d531b7c638bb69a8d0"]]){
 const stage=join(generated,id!),manifest=readFileSync(join(stage,"stage.json"));assert.equal(hash(manifest),pin);const data=JSON.parse(manifest.toString());
 for(const [path,digest] of Object.entries(data.blobs as Record<string,string>)){const target=resolve(root,path),previous=entries.get(target),base=data.bases[path];if(previous!==undefined)assert.equal(hash(Buffer.from(previous)),base);else{const live=existsSync(target)?hash(readFileSync(target)):null;if(id!=="pw"||live===base)assert.equal(live,base);else assert.equal(hash(readFileSync(join(stage,"base",base))),base)}const bytes=readFileSync(join(stage,"blob",digest));assert.equal(hash(bytes),digest);entries.set(target,bytes.toString())}
}
const target=resolve(root,"🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts"),candidate=readFileSync(join(generated,"opening-admission.ts"));assert.equal(hash(candidate),"4ebd70fc00dbbdc04bfa42f6d73c7faee2c04e006f0e7beb7e23dfcb1dbd2844");assert.equal(hash(Buffer.from(entries.get(target)!)),"625111b3eed3d57b145a44d6e948674838557b4cd0d636e4c44e874271ca026e");entries.set(target,candidate.toString());
Bun.plugin({name:"admission-cancellation-candidate",setup(builder){
 builder.onResolve({filter:/^\./},args=>{const target=resolve(dirname(args.importer),args.path);if(entries.has(target)&&!existsSync(target))return {path:target,namespace:"actor-admission"}});
 builder.onResolve({filter:/^\./,namespace:"actor-admission"},args=>{const target=resolve(dirname(args.importer.replace(/^actor-admission:/u,"")),args.path);if(existsSync(target))return {path:target,namespace:"file"};if(entries.has(target))return {path:target,namespace:"actor-admission"}});
 const filter=new RegExp("^(?:"+[...entries.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u"),load=({path}:{path:string})=>{const contents=entries.get(path);assert(contents!==undefined,path);if(path.endsWith(".json"))return {loader:"object" as const,exports:{default:JSON.parse(contents)}};if(path.endsWith("/opening-retirement.test.ts")){const fixture=entries.get(resolve(dirname(path),"opening-retirement.json"));assert(fixture);return {contents:contents.replace('import fixture from "./opening-retirement.json";',"const fixture="+fixture.trim()+";").replace(/from "(\.{1,2}\/[^\x22]+)"/gu,(_reference,specifier:string)=>"from "+JSON.stringify(resolve(dirname(path),specifier))).replace(/from "(@semio-tech\/[^\x22]+)"/gu,(_reference,specifier:string)=>"from "+JSON.stringify(Bun.resolveSync(specifier,dirname(path)))),loader:"ts" as const}}return {contents,loader:"ts" as const}};
 builder.onLoad({filter},load);builder.onLoad({filter:/.*/,namespace:"actor-admission"},load);
}});
