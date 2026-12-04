/** 🧬️ Verifies the neutral current-project transport and packed fixture with independent libraries. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {brotliDecompressSync} from "node:zlib";

const [modules,contract,fixture]=process.argv.slice(2);
const Ajv=createRequire(modules+"/entry.cjs")("ajv");
const wire=JSON.parse(readFileSync(contract,"utf8"));
const source=JSON.parse(readFileSync(fixture,"utf8"));
const schema=definition=>new Ajv({strict:true}).compile({...wire,$ref:"#/definitions/"+definition});
const request=schema("Request"),result=schema("Result");
const binding={
 version:wire.definitions.Policy.const.version,presentation:"names",backend:"directory",image:"/image",namespace:"/leases",
 capacityBytes:1024,artifactBytes:1024,filesystemBytes:1024,workspace:"/workspace",implementation:{mode:"workspace"},
};
const project={...binding,subject:"project",name:source.name};
const catalogue={...binding,subject:"projects"};
const witness="a".repeat(64);
assert(request(project),JSON.stringify(request.errors));
assert(request({...project,witness}),JSON.stringify(request.errors));
assert(request({...project,witness,selectMembers:["dependency"]}),JSON.stringify(request.errors));
assert(request({...project,witness,attestMembers:["dependency"]}),JSON.stringify(request.errors));
assert.equal(request({...project,selectMembers:["dependency"]}),false);
assert.equal(request({...project,witness,selectMembers:["dependency"],attestMembers:["dependency"]}),false);
assert.equal(request({...project,witness,selectMembers:["dependency","dependency"]}),false);
assert(request(catalogue),JSON.stringify(request.errors));
assert.equal(request({...catalogue,witness}),false);
assert.equal(request({...project,witness:"wrong"}),false);
for(const invalid of [{...project,name:undefined},{...project,presentation:"json"},{...project,implementation:{mode:"retained",rows:[]}},{...catalogue,name:"leaf"}]){
 assert.equal(request(invalid),false);
}
const current={generation:0,owners:1,modifiedMs:null};
const projectSource={root:source.root,membership:"f".repeat(64),member:source.member,global:source.global};
const response={version:binding.version,current:{...current,projectSource,witness}};
assert(result(response),JSON.stringify(result.errors));
assert(result({version:binding.version,current:{...current,witness,stale:false}}),JSON.stringify(result.errors));
assert.equal(result({version:binding.version,current:{...current,projectSource,witness,stale:false}}),false);
assert.equal(result({version:binding.version,current:{...current,projectSource,catalogue:{}}}),false);
const decode=fragment=>{
 const bytes=Buffer.from(fragment.base64,"base64");
 assert.equal(createHash("sha256").update(bytes).digest("hex"),fragment.sha256);
 assert.equal(bytes.toString("base64"),fragment.base64);
 return JSON.parse(brotliDecompressSync(bytes,{maxOutputLength:wire.definitions.Policy.const.maximumProjectExpandedBytes}).toString("utf8"));
};
assert.deepEqual(decode(projectSource.member).node,source.expected);
assert.deepEqual(decode(projectSource.global).value,{externalNodes:{},edges:[],unavailable:[]});
assert.deepEqual(decode(source.dependency).node,{name:"dependency",root:"pkg/dependency",targets:{}});
console.log("Independent packed project and closed wire checks passed");
