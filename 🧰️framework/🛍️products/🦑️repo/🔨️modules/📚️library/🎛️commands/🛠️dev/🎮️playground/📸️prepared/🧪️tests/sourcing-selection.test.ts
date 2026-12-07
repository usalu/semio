import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./sourcing-selection.json" with {type:"json"};
import {requireSourcingBootSelectionV1} from "../🟦️.ts";
test("captured Sourcing boot and selected closure must match the complete roster",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",additionalProperties:false,required:["mutation","accepted"],properties:{mutation:{enum:["none","missing-boot","missing-selected","extra-boot","extra-selected"]},accepted:{type:"boolean"}}}}}},db=new Database(":memory:"),ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"];
 try{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const selected=[...ids],boot=[...ids];if(row.mutation==="missing-boot")boot.pop();if(row.mutation==="missing-selected")selected.pop();if(row.mutation==="extra-boot")boot.push("other");if(row.mutation==="extra-selected")selected.push("other");const sql="select json_array_length(?1)=json_array_length(?3) and json_array_length(?2)=json_array_length(?3) and not exists (select value from json_each(?3) except select value from json_each(?1)) and not exists (select value from json_each(?3) except select value from json_each(?2))",oracle=Boolean(db.query(sql).values(JSON.stringify(selected),JSON.stringify(boot),JSON.stringify(ids))[0]![0]);expect(oracle).toBe(row.accepted);if(oracle)expect(()=>requireSourcingBootSelectionV1(new Set(selected),new Set(boot))).not.toThrow();else expect(()=>requireSourcingBootSelectionV1(new Set(selected),new Set(boot))).toThrow();}}finally{db.close();}
});
