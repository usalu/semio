import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve,dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
const {laneBoundPathV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧲️lane-bound/🟨️.mjs")));
const generated=resolve(process.argv[2]),live=join(generated,"live"),lane=join(generated,"lane"),manifest="owner/project.json",data="{\"demo\":true}\n",sha=createHash("sha256").update(data).digest("hex"),receipt=join(generated,"lane-receipt.json");mkdirSync(generated,{recursive:true});writeFileSync(receipt,JSON.stringify({mode:"root",liveRoot:live,snapshotRoot:lane}));
const env={SEMIO_SOURCE_SNAPSHOT_RECEIPT:receipt,SEMIO_WORKSPACE_ROOT:lane};
const policy=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔣️.json"));env[policy.environment.receipt]=receipt;
const original=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs"),source=readFileSync(original,"utf8").replace(/from\s*(["'])(\.{1,2}\/[^"']+)\1/g,(match,quote,path)=>"from "+quote+pathToFileURL(resolve(dirname(original),path)).href+quote);
async function reader(root,index){const metadata={version:1,root,sources:[{path:manifest,sha256:sha}]},images={version:1,images:[{path:manifest,byteLength:Buffer.byteLength(data),text:data}]},transpiler=new Bun.Transpiler({loader:"js",define:{"import.meta.semioCapturedPhysicalSources":JSON.stringify(metadata),"import.meta.semioCapturedPhysicalSourceImages":JSON.stringify(images)}}),output=join(generated,"revision-"+index+".mjs");writeFileSync(output,transpiler.transformSync(source));return import(pathToFileURL(output).href+"?"+index)}
const liveReader=await reader(live,"live"),laneReader=await reader(lane,"lane"),mapped=laneBoundPathV1(join(live,manifest),env);assert.equal(mapped,join(lane,manifest));assert.equal(liveReader.captureBoundedSourceRevisionV1(join(live,manifest),1024,true).text,data);assert.throws(()=>liveReader.captureBoundedSourceRevisionV1(mapped,1024,true),/Undeclared compiler-captured physical Source read refused/);assert.equal(laneReader.captureBoundedSourceRevisionV1(mapped,1024,true).text,data);console.log("captured live root refuses the mapped lane; captured lane root accepts it");
