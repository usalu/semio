import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [ajv,scratch]=process.argv.slice(2);
const {default:Ajv}=await import(pathToFileURL(ajv).href);
const root=process.cwd();
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go";
const wire=await Bun.file(join(root,path,"🔣️.json")).json();
const fixture=await Bun.file(join(root,path,"🧪️tests","outer-plan.json")).json();
const checker=new Ajv({strict:true});
const request=checker.compile(wire.definitions.PlanRequest);
const reply=checker.compile(wire.definitions.PlanReply);
for(const row of fixture.cases){
 const value={version:1,cwd:join(scratch,row.cwd),files:row.files,language:"en",...row.extra===undefined?{}:{extra:row.extra}};
 assert.equal(request(value),row.extra===undefined,row.id);
}
assert.equal(request({version:1,cwd:scratch,files:["a_test.go"],language:"en",unexpected:true}),false);
assert.equal(request({version:1,cwd:scratch,files:Array.from({length:17},(_,index)=>`a${index}_test.go`),language:"en"}),false);
assert.equal(request({version:1,cwd:scratch,files:["a_test.go"],language:"fr"}),false);
assert.ok(reply({version:1,plan:{version:1,files:[]},used:["a_test.go","go.mod"]}));
assert.equal(reply({version:1,plan:{version:1,files:[]},used:["go.mod","go.mod"]}),false);
assert.equal(reply({version:1,plan:{version:1,files:[]}}),false);
console.log(JSON.stringify({fixtures:fixture.cases.length,additionalChecks:6,validator:"Ajv"}));
