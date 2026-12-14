import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import fixture from "../../../../../../../../🔨️modules/🎭️actor/🧪️tests/🗞️typed-operation-page/🧫️fixtures/🔣️.json" with {type:"json"};
test("declared verb lane names cover every typed lane and shared page fixture",()=>{
 const schema={type:"array",uniqueItems:true,items:{type:"object",required:["name","tag"],additionalProperties:false,properties:{name:{type:"string"},tag:{type:"integer",minimum:0,maximum:255}}}};
 expect(new Ajv().compile(schema)(fixture.lanes)).toBe(true);
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),owner=readFileSync(new URL("../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs",import.meta.url),"utf8");
 const body=owner.split("pub enum TypedOperationResultLane {")[1]!.split("}\n")[0]!;const variants=[...body.matchAll(/^\s*([A-Z][A-Za-z]+),/gm)].map(x=>x[1]);
 const names=new Map([...source.matchAll(/TypedOperationResultLane::([A-Za-z]+)\s*=>\s*"([A-Za-z]+)"/g)].map(x=>[x[1],x[2]]));
 expect([...names.keys()].sort()).toEqual(variants.sort());for(const row of fixture.lanes)expect([...names.values()]).toContain(row.name);expect(names.get("EphemeralWrite")).toBe("ephemeralWrite");
});
