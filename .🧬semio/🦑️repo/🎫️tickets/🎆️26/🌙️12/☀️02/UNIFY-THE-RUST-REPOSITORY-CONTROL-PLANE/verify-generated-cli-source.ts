import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Glob} from "bun";
import {blake3} from "@noble/hashes/blake3.js";
import type {CargoUnitObservationV1} from "@semio-tech/process/artifacts/native-build/receipt";
import type {CargoCompilationGraphV1,CargoCompilationUnitV1} from "@semio-tech/process/artifacts/native-build/units";
const root=resolve(process.argv[2]!),logs=resolve(process.argv[3]!),repo=resolve(process.cwd());
const owner=join(repo,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build");
const {cargoGeneratedInputWitnessesV1,verifyCargoGeneratedSourcesV1}=await import(join(owner,"📥️source/🏭️generated-owner/🦀️compiler/🟦️.ts"));
const {cargoDepInfoChecksumsV1,cargoDepInfoSourcesV1}=await import(join(owner,"🧾️receipt/🟦️.ts"));
const messages=readFileSync(logs,"utf8").trim().split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line));
const binary=messages.find(row=>row.reason==="compiler-artifact"&&row.target.kind.includes("bin"));
const scripts=messages.filter(row=>row.reason==="build-script-executed");
assert.equal(scripts.length,1);
assert.equal(scripts[0].package_id,binary.package_id);
const name="build-verbs.rs",produced=join(scripts[0].out_dir,name),source=readFileSync(produced),checksum=Buffer.from(blake3(source)).toString("hex");
const sha256=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const depInfo=[...new Glob("**/*.d").scanSync({cwd:root,absolute:true})].flatMap(path=>{
 const data=readFileSync(path),text=data.toString(),checksums=cargoDepInfoChecksumsV1(text);
 return checksums.some(row=>row.path.endsWith(name))?[{path,sha256:sha256(data),baseDirectory:repo,sources:cargoDepInfoSourcesV1(text),checksums}]:[];
});
assert.ok(depInfo.length);
assert.ok(depInfo.some(dep=>dep.checksums.some(row=>row.path.endsWith(name)&&row.blake3===checksum&&row.length===source.length)));
const unit={id:"verified",name:binary.target.name,packageName:"generated-origin",packageId:binary.package_id,manifest:binary.manifest_path,entry:binary.target.src_path,features:binary.features,compilerCfg:[]} as CargoCompilationUnitV1;
const graph:CargoCompilationGraphV1={version:1,workspaceRoot:root,roots:[unit.id],units:[unit]};
const observations:CargoUnitObservationV1[]=[{message:binary,observedAtMs:0,depInfo,artifacts:[],inputs:[{path:produced,kind:"file",sha256:sha256(source)}]}];
const files=new Map([[name,true]]),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
const verify=(maxSourceFiles:number)=>verifyCargoGeneratedSourcesV1(graph,new Map([[unit.id,{files,authored:{files:1,bytes:102,lines:2},limits:{version:1,maxSourceFiles,maxSourceBytes:4096,maxActiveLines:16}}]]),observations,scripts,root,control);
assert.deepEqual(cargoGeneratedInputWitnessesV1(unit,files,observations,scripts,root),[{path:produced,rustSource:true,sha256:sha256(source),blake3:checksum,length:source.length}]);
await verify(2);
await assert.rejects(verify(1));
assert.throws(()=>cargoGeneratedInputWitnessesV1(unit,files,observations,[{...scripts[0],package_id:"foreign"}],root));
try{
 writeFileSync(produced,source.toString().replace('"run"','"bad"'));
 await assert.rejects(verify(2),/Compiler-attested generated Rust Source changed/);
}finally{writeFileSync(produced,source);}
console.log(JSON.stringify({compiler:binary.target.name,buildScriptReceipts:scripts.length,checksum,generatedBytes:source.length,checks:["same-package-and-target","file-budget","foreign-producer","modified-bytes"]}));
