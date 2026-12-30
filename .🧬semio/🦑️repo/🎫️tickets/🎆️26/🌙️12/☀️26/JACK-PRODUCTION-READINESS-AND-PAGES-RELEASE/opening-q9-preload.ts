import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),entries=new Map<string,string>(),hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
for(const [id,pin] of [["pw","f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556"],["q9","84d02e1c2da4d9cdd0a5a838f43b9957fb0fd770a3302d4eece348a798bf2012"]]){
 const stage=join(generated,id!),manifest=readFileSync(join(stage,"stage.json"));assert.equal(hash(manifest),pin);const data=JSON.parse(manifest.toString());
 for(const [path,digest] of Object.entries(data.blobs as Record<string,string>)){const target=resolve(root,path),previous=entries.get(target),base=data.bases[path];if(previous!==undefined)assert.equal(hash(Buffer.from(previous)),base);else{const live=existsSync(target)?hash(readFileSync(target)):null;if(id!=="pw"||live===base)assert.equal(live,base);else assert.equal(hash(readFileSync(join(stage,"base",base))),base)}const bytes=readFileSync(join(stage,"blob",digest));assert.equal(hash(bytes),digest);entries.set(target,bytes.toString())}
}
Bun.plugin({name:"exact-q7-actor-retirement",setup(builder){
 builder.onResolve({filter:/^\./},args=>{const target=resolve(dirname(args.importer),args.path);if(entries.has(target)&&!existsSync(target))return {path:target,namespace:"q7-retirement"}});
 builder.onResolve({filter:/^\./,namespace:"q7-retirement"},args=>{const target=resolve(dirname(args.importer.replace(/^q7-retirement:/u,"")),args.path);if(existsSync(target))return {path:target,namespace:"file"};if(entries.has(target))return {path:target,namespace:"q7-retirement"}});
 const filter=new RegExp("^(?:"+[...entries.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u"),load=({path}:{path:string})=>{const contents=entries.get(path);assert(contents!==undefined,path);if(path.endsWith(".json"))return {loader:"object" as const,exports:{default:JSON.parse(contents)}};if(path.endsWith("/opening-retirement.test.ts")||path.endsWith("/opening-admission.test.ts")||path.endsWith("/opening-route.test.ts")){let mapped=contents;for(const name of ["opening-retirement.json","opening-admission-cases.json","opening-route-cases.json"]){const fixture=entries.get(resolve(dirname(path),name));if(fixture){const literal="const fixture="+fixture.trim()+";",specifier='import fixture from "./'+name+'"';mapped=mapped.replace(specifier+";",literal).replace(specifier+' with {type:"json"};',literal)}}mapped=mapped.replace(/from "(\.{1,2}\/[^\x22]+)"/gu,(_reference,specifier:string)=>"from "+JSON.stringify(resolve(dirname(path),specifier))).replace(/from "(@semio-tech\/[^\x22]+)"/gu,(_reference,specifier:string)=>"from "+JSON.stringify(Bun.resolveSync(specifier,dirname(path))));return {contents:mapped,loader:"ts" as const}}return {contents,loader:"ts" as const}};
 builder.onLoad({filter},load);builder.onLoad({filter:/.*/,namespace:"q7-retirement"},load);
}});
