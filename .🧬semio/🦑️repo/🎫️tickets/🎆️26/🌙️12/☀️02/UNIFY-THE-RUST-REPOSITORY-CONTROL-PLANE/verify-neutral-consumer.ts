import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {realpath} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import Ajv2020 from "ajv/dist/2020";

const [workspace,namespace] = process.argv.slice(2).map(path=>resolve(path));
const policy = (await Bun.file(join(namespace,"🧬️schema/🔣️.json")).json()).$defs.Protocol.const;
const owner = dirname(join(workspace,policy.managed.consumerSchema)).replace(/\/🧬️schema$/u,"");
const full = await Bun.file(join(workspace,policy.managed.consumerSchema)).json();
const fixture = await Bun.file(join(namespace,"🧫️fixtures/neutral-consumer.json")).json();
const check = new Ajv2020({strict:false}).compile({$defs:full.$defs,$ref:"#/$defs/Consumer"});
const endpoint = policy.directory;
const root = "/fixture/workspace";
const generation = fixture.generation;
for(const item of fixture.cases){
 const record = {version:1,purpose:"dependency-consumer",root,atMs:0,rows:[{scope:".",generation,links:[endpoint]}]};
 const row = record.rows[0];
 ({
  exact:()=>{},
  "other-root":()=>{record.root+="/other";},
  "other-generation":()=>{row.generation="b".repeat(64);},
  "missing-endpoint":()=>{row.links=["child/"+endpoint];},
  "duplicate-scope":()=>{record.rows.push(structuredClone(row));},
  "duplicate-endpoint":()=>{row.links.push(endpoint);},
  "foreign-field":()=>{record.foreign=true;},
  "no-root-scope":()=>{row.scope="child";}
 })[item.name]();
 const claims = record.rows.filter(row=>row.scope===".");
 const result = !check(record)||record.root!==root||claims.length>1 ? null
  : claims.length===1 && claims[0].generation===generation && claims[0].links.filter(link=>link===endpoint).length===1;
 assert.equal(result,item.agree,item.name);
}
const tools = await import(join(owner,"🟦️.ts"));
const target = await realpath(join(workspace,endpoint));
const image = dirname(target),store = dirname(dirname(image));
const ready = await Bun.file(join(image,"bindings.json")).json();
const protocol = full.$defs.Protocol.const;
const id = createHash("sha256").update(workspace).digest("hex").slice(0,protocol.idUnits);
assert.equal(id,tools.dependencyConsumerIdV1(workspace));
const claim = await Bun.file(join(store,protocol.directory,id+protocol.suffix)).json();
assert(check(claim));
const scope = claim.rows.find(row=>row.scope===".");assert(scope.links.includes(endpoint));
assert.equal(scope.generation,ready.generation);
const rootBinding = tools.resolveDependencyBindingsV1(ready.bindings,workspace,store).filter(row=>row.sourceDirectory===join(workspace,endpoint));
assert.equal(rootBinding.length,1);
assert.equal(await realpath(rootBinding[0].targetDirectory),target);
console.log(JSON.stringify({vectors:fixture.cases.length,root:workspace,generation:scope.generation,physicalTarget:target,consumer:id}));
