import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

let text = readFileSync(join(import.meta.dirname, "nq-gate.ts"), "utf8");
const replace = (before: string, after: string) => { assert.equal(text.split(before).length, 2, before.slice(0, 100)); text = text.replace(before, after); };
replace('import {releaseRunId,releasePreparationStages,requirePreparationBatchLog,managedSourceCutLine} from "./release-run-cut";', 'import {releaseRunId} from "./release-run-cut";\nimport {r2Pins,managedR2SourceCutLine} from "./r2-managed-cut";\nimport {verifyR2PreparationSelectionV1} from "./r2-preparation-verifier";');
replace('preparation=process.argv[2],inspect=process.argv[3]==="--inspect";\nassert(preparation&&releaseRunId.test(preparation)&&process.argv.length===(inspect?4:3));', 'oldRun=process.argv[2],preparation=process.argv[3],inspect=process.argv[4]==="--inspect";\nassert(oldRun&&preparation&&releaseRunId.test(oldRun)&&releaseRunId.test(preparation)&&process.argv.length===(inspect?5:4));');
const start = text.indexOf('const transport=[] as '), end = text.indexOf('const changedBases=async()=>', start);
assert(start >= 0 && end > start);
text = text.slice(0, start) + `const transport=[] as {path:string;sha:string}[];
const mp=await inventory("mp");assert.equal(hash(JSON.stringify(mp.map(row=>[row.path,row.sha]))),"91439b6b2d7514142548f8ea385e95be05c5a7872d600bbdbd661346f96672c4");transport.push(...mp);
const r2Bytes=await readFile(join(generated,"r2/stage.json"));assert.equal(hash(r2Bytes),r2Pins.stageSha256);const r2=JSON.parse(r2Bytes.toString());assert.equal(r2.id,"r2");assert.deepEqual(r2.deletes,[]);
const r2Rows=Object.entries<string>(r2.blobs).sort(([a],[b])=>a<b?-1:a>b?1:0);assert.equal(r2Rows.length,4);assert.equal(hash(JSON.stringify(r2Rows)),r2Pins.inventorySha256);
for(const [path,sha] of r2Rows){assert.equal(hash(await readFile(join(generated,"r2/blob",sha))),sha,path);transport.push({path,sha})}
const selected=await verifyR2PreparationSelectionV1({root,oldRun,selectedRun:preparation});
assert.equal(selected.oldRun,oldRun);assert.equal(selected.selectedRun,preparation);assert.equal(selected.stageSha256,r2Pins.stageSha256);assert.equal(selected.inventorySha256,r2Pins.inventorySha256);
const selectedBytes=JSON.stringify(selected);
` + text.slice(end);
replace('if(inspect){console.log(JSON.stringify({stage:"nz",preparation,state:record.state,changedBases:changed,transport:transport.length}));process.exit(0)}\nassert.equal(record.state,"finished");assert.equal(record.exitCode,0);const logBytes=await readFile(logPath);requirePreparationBatchLog(logBytes.toString());assert.deepEqual(changed,[],"Stage bases changed; create a newly verified successor");', 'if(inspect){console.log(JSON.stringify({stage:"nz",oldRun,preparation,changedBases:changed,transport:transport.length}));process.exit(0)}\nassert.deepEqual(changed,[],"Stage bases changed; create a newly verified successor");');
replace('assert.equal(hash(await readFile(recordPath)),hash(recordBytes));assert.equal(hash(await readFile(logPath)),hash(logBytes));', 'assert.equal(JSON.stringify(await verifyR2PreparationSelectionV1({root,oldRun,selectedRun:preparation})),selectedBytes);assert.equal(hash(await readFile(join(generated,"r2/stage.json"))),r2Pins.stageSha256);for(const [path,sha] of r2Rows)assert.equal(hash(await readFile(join(generated,"r2/blob",sha))),sha,path);');
replace('console.log(managedSourceCutLine(preparation));', 'console.log(managedR2SourceCutLine(selected));');
replace('assert.equal(stage.deletes.length,6);', 'assert.equal(stage.deletes.length,6);const verifyVerifier=async()=>assert.equal(hash(await readFile(join(ticket,"r2-preparation-verifier.ts"))),"dda68c73c5d7d0da1106db27ec9792338a1ede1ed2c551a4d4dc54a6828108d7");await verifyVerifier();');
replace('const verify=async(overlay:string)=>{assert.equal(', 'const verify=async(overlay:string)=>{await verifyVerifier();assert.equal(');
replace('import {r2Pins,managedR2SourceCutLine}', 'import {r2Pins,managedR2SourcePins,managedR2SourceCutLine}');
replace('directory=join(generated,"nz")', 'directory=join(generated,managedR2SourcePins.stage)');
replace('assert.equal(hash(manifest),"08d8721b7555d98b18dc6d58469291ae5ee115f2500379f00913c83229ced2d0")','assert.equal(hash(manifest),managedR2SourcePins.manifest)');
replace('assert.equal(stage.id,"nz")','assert.equal(stage.id,managedR2SourcePins.stage)');
replace('const rows=await inventory("nz")','const rows=await inventory(managedR2SourcePins.stage)');
replace('"dc67e52f81bab1fc67cf2f76aeaa4c5afb4829f9e2ce5ed1ced6e9c6c0ee76f4"','managedR2SourcePins.inventory');
replace('stage:"nz",oldRun','stage:managedR2SourcePins.stage,oldRun');
new Bun.Transpiler({loader:"ts"}).transformSync(text);
const target=join(import.meta.dirname,"nq-r2-gate.ts");
if(process.argv[2]==="--verify")assert.equal(readFileSync(target,"utf8"),text);else {assert.equal(process.argv.length,2);writeFileSync(target,text,{flag:"wx"})}
