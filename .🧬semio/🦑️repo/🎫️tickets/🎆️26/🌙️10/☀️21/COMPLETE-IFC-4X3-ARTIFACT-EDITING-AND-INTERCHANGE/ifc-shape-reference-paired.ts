import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
import {sourceFile,preimage,shapeReference} from "./ifc-shape-reference-overlay.ts";
import {createHash} from "node:crypto";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),entry=resolve(root,"🧬️schema/🔺️diff/🟦️.ts"),input=readFileSync(sourceFile,"utf8");assert.equal(createHash("sha256").update(input).digest("hex"),preimage);const contents=shapeReference(input),modules=[];
for(const kind of ["baseline","candidate"]){const build=await Bun.build({entrypoints:[entry],target:"bun",format:"esm",plugins:kind==="baseline"?[]:[{name:"shape-reference",setup(b){b.onLoad({filter:/native-shape[.]ts$/},({path})=>resolve(path)===sourceFile?{contents,loader:"ts"}:undefined)}}]});assert.ok(build.success,build.logs.join("\n"));const path=resolve(import.meta.dirname,"🗑️generated","shape-reference-"+kind+".mjs");await Bun.write(path,build.outputs[0]);modules.push(await import(pathToFileURL(path).href))}
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),snapshot=await parseIfc4x3Step(await Bun.file(root+"/🧪️fixtures/official-cert/Infra-Landscaping.ifc").text(),{batchSize:4096});
for(const [trial,which] of [0,1,1,0,1,0,0,1,0,1].entries()){const mod=modules[which]!,counts:Record<string,number>={},options={yieldEvery:4096,onProgress:(p:{phase:string})=>{counts[p.phase]=(counts[p.phase]??0)+1}};const start=performance.now(),out=await mod.runIfcEditAsync(mod.captureIfcGraphSteps(snapshot,"validateBase",options),options);const ms=performance.now()-start;assert.deepEqual(out,snapshot);console.log(JSON.stringify({trial,kind:which?"candidate":"baseline",ms,counts}));}
