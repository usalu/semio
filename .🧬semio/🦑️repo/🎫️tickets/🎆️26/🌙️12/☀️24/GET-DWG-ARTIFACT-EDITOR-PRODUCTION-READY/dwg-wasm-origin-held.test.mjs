import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve,join,relative,isAbsolute,sep} from "node:path";
const source=await readFile(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts"),"utf8");
new Bun.Transpiler({loader:"ts"}).transformSync(source);
const start=source.indexOf("function wasmPackageOriginV1("),end=source.indexOf("\n}\n",start)+2;assert.ok(start>=0&&end>start);
const helper=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)+"\nexport {wasmPackageOriginV1};").replace(/export\s*\{[^}]+\};?/g,"");
const root=resolve("frozen-candidate"),cwd=join(root,"component"),manifest=join(cwd,"Cargo.toml");
const records=new WeakMap(),issued={},control={};records.set(issued,{cwd,manifest,control});
const requireSelection=(token,cwd,manifest,actual)=>{const entry=records.get(token);if(!entry||entry.cwd!==cwd||entry.manifest!==manifest||entry.control!==actual)throw Error("Actual admitted Cargo selection and writer control required");};
const origin=Function("resolve","join","relative","isAbsolute","sep","realpathSync","requireAdmittedCargoSelectionV1",helper+";return wasmPackageOriginV1;")(resolve,join,relative,isAbsolute,sep,x=>x,requireSelection);
for(const kind of ["fresh","reuse"]){const result=origin(issued,root,cwd,control);assert.deepEqual(result,{workspaceRoot:root,cwd,manifest});assert.ok(Object.isFrozen(result));assert.ok(source.includes(kind==="fresh"?"return {files,origin,owner:readWasmPackageOwnerV1({version:1":"return {files,origin,owner:readWasmPackageOwnerV1(JSON.parse"));}
assert.throws(()=>origin({},root,cwd,control));assert.throws(()=>origin(issued,root,join(root,"other"),control));assert.throws(()=>origin(issued,root,cwd,{}));assert.throws(()=>origin(issued,resolve("other-candidate"),cwd,control));
assert.ok(source.includes("produced.provenance,produced.origin"));assert.ok(source.includes("owner:Object.freeze({...owner}),sources,origin,control:options.control,recheck"));
console.log("origin helper stub cases passed; fresh and reuse propagation source-checked");
