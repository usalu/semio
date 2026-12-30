import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"q4"),h=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex"),one=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique anchor: "+a.slice(0,100));return s.replace(a,()=>b)},manifest=await readFile(join(stage,"stage.json"));assert.equal(h(manifest),"bbfa68556e85b150f75813294945b37b9b9baf50c72d19167a54c193e843f8ce");
const data=JSON.parse(manifest.toString()),workerPath=Object.keys(data.blobs).find(path=>path.includes("actor-loading-and-replies"));assert(workerPath);const workerBytes=await readFile(join(stage,"blob",data.blobs[workerPath]));assert.equal(h(workerBytes),data.blobs[workerPath]);let worker=workerBytes.toString();
worker=one(worker,'import { ShardCoreModules }','import { originalOperationWorkerSource } from "../../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🎟️retained-turn/🟦️.ts";\nimport { ShardCoreModules }');
worker=one(worker,'  return `const driveYieldChannel','  return `const WorkerOriginalOperationSource = (() => { ${originalOperationWorkerSource()} ; return OriginalOperationSource; })();\nconst driveYieldChannel');
worker=one(worker,'      adoption.adopted = true;\n      return { admission: originalAdmission, returned:', '      const originalSource = new WorkerOriginalOperationSource(originalAdmission, operationClockUs);\n      adoption.adopted = true;\n      return { source: originalSource, returned:');
const bridgePath="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts",bridgeBytes=await readFile(resolve(root,bridgePath));let bridge=bridgeBytes.toString();
bridge=one(bridge,'  const { admission: originalAdmission, returned: originalReturn } = acquireOriginal();\n  const originalSource = new OriginalOperationSource(originalAdmission, () => hostShim.operationClockUs());','  const { source: originalSource, returned: originalReturn } = acquireOriginal();');
const rows=[{path:workerPath,base:h(workerBytes),file:"opening-source-worker.ts",text:worker},{path:bridgePath,base:h(bridgeBytes),file:"opening-source-bridge.ts",text:bridge}];for(const row of rows){const bytes=Buffer.from(row.text);await writeFile(join(generated,row.file),bytes);console.log(JSON.stringify({path:row.path,base:row.base,after:h(bytes),file:row.file}))}
