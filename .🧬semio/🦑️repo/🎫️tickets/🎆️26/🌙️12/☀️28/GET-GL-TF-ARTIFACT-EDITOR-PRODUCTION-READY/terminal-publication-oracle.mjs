import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const fixture = JSON.parse(await readFile(new URL("./terminal-publication-fixture.json", import.meta.url), "utf8"));
const validate = new Ajv().compile({type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["name","events","state","published"],additionalProperties:false,properties:{name:{type:"string"},events:{type:"array",items:{enum:["seal","busy","cancel","retry","drain"]}},state:{enum:["retired","published"]},published:{enum:[0,1]}}}}}});
assert(validate(fixture), JSON.stringify(validate.errors));
for (const item of fixture.cases) {
  let phase = "work", owner = "work", published = 0;
  for (const event of item.events) {
    if (event === "seal" && phase === "work") { phase = "pending"; owner = "job"; }
    else if (event === "busy" && phase === "pending") assert.equal(owner, "job");
    else if (event === "retry" && phase === "pending") { phase = "published"; owner = "host"; published++; }
    else if (event === "cancel" && phase !== "published" && phase !== "retired") phase = "closing";
    else if (event === "drain" && phase === "closing") { phase = "retired"; owner = "none"; }
  }
  assert.equal(phase, item.state, item.name);
  assert.equal(published, item.published, item.name);
  assert.equal(owner, phase === "retired" ? "none" : "host");
}
console.log(`${fixture.cases.length} terminal publication ownership vectors passed independent AJV replay`);
