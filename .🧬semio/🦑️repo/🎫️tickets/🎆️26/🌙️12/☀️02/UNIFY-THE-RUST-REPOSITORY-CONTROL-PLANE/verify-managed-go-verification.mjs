/** 🐹️ Check the Rust verifier with the authored retained JavaScript pattern and Ajv. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {pathToFileURL} from "node:url";
import {join} from "node:path";
const [worker,workspace,ajv]=process.argv.slice(2);
const setup=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup");
const table=JSON.parse(readFileSync(join(setup,"🔣️.json"),"utf8"));
const contract=JSON.parse(readFileSync(join(setup,"📋️report/🧬️schema/🔣️.json"),"utf8"));
const policy=table.tools.find(row=>row.id==="go");
const cases=JSON.parse(readFileSync(join(setup,"📋️report/🧪️tests/go-probes.json"),"utf8"));
const {default:Ajv}=await import(pathToFileURL(ajv).href);
const check=new Ajv({strict:false}).compile({definitions:contract.definitions,$ref:"#/definitions/Request"});
const capture=(input)=>spawnSync(worker,[contract.definitions.Protocol.const.argument],{
 input:JSON.stringify(input),encoding:"utf8",timeout:10000,
});
for(const language of ["en","de"]){
 for(const row of cases){
  const found=new RegExp(policy.probe.pattern,"mu").exec(row.output)?.[1]??null;
  const status=found===null?"failed":found===row.pin||found.startsWith(row.pin+".")?"ok":"differs";
  assert.deepEqual({found,status},{found:row.found,status:row.status});
  const base={version:1,language,catalogue:table.messages,runtime:null};
  const goProbe={policy,pin:row.pin,output:row.output,location:"/verified/go"};
  const input={...base,goProbe};
  assert.ok(check(input),JSON.stringify(check.errors));
  const retained=capture({...base,reports:[{id:"go",pin:row.pin,found,status,location:goProbe.location}]});
  const native=capture(input);
  assert.equal(retained.status,0,retained.stderr||String(retained.error));
  assert.equal(native.status,0,native.stderr||String(native.error));
  assert.equal(native.stdout,retained.stdout,row.name);
 }
}
const base={version:1,language:"en",catalogue:table.messages,runtime:null};
const goProbe={policy,pin:"1.2.3",output:"go version go1.2.3",location:"/verified/go"};
for(const input of [{...base,goProbe,reports:[]},{...base,goProbe:{...goProbe,output:"x".repeat(65537)}},
 {...base,goProbe:{...goProbe,policy:{...policy,probe:{...policy.probe,pattern:".*"}}}}]){
 const result=capture(input);
 assert.equal(result.status,2,result.stderr);
 assert.equal(result.stdout,"");
}
console.log(JSON.stringify({paired:cases.length*2,refused:3}));
