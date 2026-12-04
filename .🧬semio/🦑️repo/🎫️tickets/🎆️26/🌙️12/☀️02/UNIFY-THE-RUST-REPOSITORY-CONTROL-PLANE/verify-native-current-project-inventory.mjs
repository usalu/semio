/** 🧬️ Verifies the neutral compacted-input wire and existing inventory value policy. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";

const [modules,library]=process.argv.slice(2);
const project=library+"/🏗️build/🕸️graph/🕰️generations/📖️documents";
const input=library+"/🏗️build/📥️inputs";
const parse=path=>JSON.parse(readFileSync(path,"utf8"));
const {createSourceInventoryDataV1}=await import(pathToFileURL(input+"/📋️data/🟨️.mjs"));
const policy=parse(input+"/🧮️digest/📥️read/🧬️schema/🔣️.json").definitions.Policy.const;
const owner=createSourceInventoryDataV1(policy),wire=parse(project+"/📡️worker/🔣️.json");
const corpus=parse(project+"/🧪️tests/project-inventory.json");
const Ajv=createRequire(modules+"/entry.cjs")("ajv");
const compile=definition=>new Ajv({strict:true}).compile({...wire,$ref:"#/definitions/"+definition});
const request=compile("Request"),result=compile("Result");
const bindings={version:wire.definitions.Policy.const.version,presentation:"names",backend:"directory",image:"/image",namespace:"/leases",
 capacityBytes:1024,artifactBytes:1024,filesystemBytes:1024,workspace:"/workspace",implementation:{mode:"workspace"},subject:"project",name:"leaf",witness:"a".repeat(64)};
const records=corpus.cases.map(({namespace,digest})=>({namespace,digest}));
assert(request({...bindings,selectInputs:records}),JSON.stringify(request.errors));
assert(request({...bindings,attestInputs:records,attestMembers:["dependency"]}),JSON.stringify(request.errors));
for(const invalid of [{...bindings,selectInputs:records,witness:undefined},{...bindings,selectInputs:records,attestInputs:records},
 {...bindings,selectInputs:[...records,records[0]]},{...bindings,selectInputs:[{namespace:"inference",digest:records[0].digest}]}]){
 assert.equal(request(invalid),false);
}
const returned=corpus.cases.map(({namespace,digest,text})=>({namespace,digest,base64:Buffer.from(text).toString("base64")}));
assert(result({version:bindings.version,current:{generation:0,owners:1,modifiedMs:null,witness:bindings.witness,inventorySources:returned}}),JSON.stringify(result.errors));
assert.deepEqual([...new Set(records.map(row=>row.namespace))],parse(input+"/💾️storage/🧬️schema/🔣️.json").enum.filter(name=>name.startsWith("build-")));
for(const row of corpus.cases){
 assert.equal(createHash("sha256").update(row.text).digest("hex"),row.digest);
 const unpack=()=>{
  const value=JSON.parse(row.text);
  return row.namespace==="build-input-closures"?owner.captureSourceInputInventoryV1(value,"/workspace").value.files.map(path=>"{workspaceRoot}/"+path):
   ["{workspaceRoot}/Cargo.lock","{workspaceRoot}/"+owner.captureCargoLockInventoryV1(value,"/workspace").value.manifest];
 };
 if(row.files===null)assert.throws(unpack);
 else assert.deepEqual(unpack(),row.files);
}
const ts=createRequire(modules+"/entry.cjs")("typescript");
const path=library+"/🏗️build/🕸️graph/📁️workspace/🟦️.ts";
const source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
const declaration=name=>source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);
const retained=declaration("portableInputs").body.getText(source);
assert(retained.indexOf("captureInferenceInventoryReferencesV1(")>=0);
assert(retained.indexOf("captureInferenceInventoryReferencesV1(")<retained.indexOf("readInventoryRecordLeanV1("));
assert(retained.includes("withRepositoryBuildGraphConsumerV1(root,control"));
assert(retained.includes("captureSourceInputInventoryV1(file.value,root).value.files"));
assert(retained.includes("captureCargoLockInventoryV1(file.value,root).value.manifest"));
const shared=["portableGraphInputTokenV1","collectPortableGraphInputsV1","expandPortableGraphInputsV1"].map(name=>declaration(name).getText(source).replace(/^export /u,"")).join("\n");
const compiled=ts.transpileModule(shared,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const limits=parse(library+"/🏗️build/🕸️graph/🧬️schema/🔣️.json").definitions.Limits.const;
const {collectPortableGraphInputsV1,expandPortableGraphInputsV1}=new Function("GRAPH_LIMITS_V1",compiled+";return {collectPortableGraphInputsV1,expandPortableGraphInputsV1};")(limits);
const sourceKey="SEMIO_SOURCE_CLOSURE_"+corpus.cases[0].digest,lockKey="SEMIO_CARGO_LOCK_"+corpus.cases[1].digest;
const raw={targets:{build:{inputs:[{env:sourceKey},"literal",{env:lockKey},{env:sourceKey}]}}};
const noOp=()=>{};
assert.deepEqual([...collectPortableGraphInputsV1(raw,noOp).keys()].sort(),[lockKey,sourceKey]);
const projection=expandPortableGraphInputsV1(raw,new Map([[sourceKey,corpus.cases[0].files],[lockKey,corpus.cases[1].files]]),noOp);
assert.deepEqual(projection.targets.build.inputs,[...corpus.cases[0].files,"literal",...corpus.cases[1].files,...corpus.cases[0].files]);
assert.throws(()=>expandPortableGraphInputsV1(raw,new Map(),noOp),/Held portable graph inventory required/);
console.log("Independent inventory wire, digest, namespaces, retained custody and expansion checks passed");
