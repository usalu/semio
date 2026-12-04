import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {finalPlacementLineV1} from "../🟦️.ts";

test("final placement diagnostics are bounded and limited to final candidates",()=>{
 const validate=new Ajv({strict:false}).compile(schema);expect(validate(fixture)).toBe(true);
 for(const row of fixture.cases){const line=finalPlacementLineV1({...row,crate:"x",target:"wasm32-wasip2"});expect(line!==undefined,row.name).toBe(row.visible);if(line){expect(line.length).toBeLessThan(512);expect(JSON.parse(line.slice(line.indexOf("{")))).toMatchObject({crate:"x",target:"wasm32-wasip2",outcome:row.event,primary:row.primary,linked:row.linked});}}
 expect(finalPlacementLineV1({mode:"finals",primary:true,linked:true,finalTarget:true,event:"x".repeat(1000),crate:"x\n".repeat(1000),target:"y".repeat(1000)})!.length).toBeLessThan(512);
});
