import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const [root,ajv]=process.argv.slice(2);
const { default:Ajv }=await import(pathToFileURL(ajv).href);
const native=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket");
const load=path=>JSON.parse(readFileSync(path,"utf8"));
const definitions=load(resolve(native,"🧬️schema/🔣️.json")).definitions;
const engine=new Ajv({strict:true});
let count=0;
for(const [file,kind] of [["🔣️.json","TerminalCase"],["lifecycle.json","LifecycleCase"]]){
  const validate=engine.compile({definitions,$ref:"#/definitions/"+kind});
  for(const row of load(resolve(native,"🧪️tests",file))){
    assert.equal(validate(row),true,JSON.stringify(validate.errors));
    count++;
  }
}
console.log("Scheduler neutral Ajv vectors "+count);
