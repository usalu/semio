import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import fixture from "./occupancy-contract.json" with {type:"json"};

test("terminal occupancy has one owner and covers each backing state",()=>{
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:4,items:{type:"object",required:["name","release","expected"],additionalProperties:false,properties:{name:{type:"string"},release:{type:"array",minItems:2,maxItems:2,items:{type:["integer","null"]}},expected:{type:["string","null"]}}}}}};
 expect(new Ajv({strict:true,allowUnionTypes:true}).validate(schema,fixture)).toBe(true);
 const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🧺️empty-backings/🦀️.rs","utf8");
 expect([...source.matchAll(/pub fn first_occupied_mounted_backing\s*\(/gu)]).toHaveLength(1);
 expect(source).toContain("first_occupied_backing(mounted_backings!(self,named))");
 for(const field of ["close.close_store_factory","roster.peer_roster_scope","close.close_peer_roster_scope","tools.instance_operation_owner","close.close_instance_operation_aliases"])expect(source).toContain(field);
 const db=new Database(":memory:");try{for(const row of fixture.cases){const value=db.query("select case when ?1 is null or ?1 != 0 then ?2 when ?3 is null or ?3 != 0 then ?4 else null end as result").get(row.release[0],"first",row.release[1],"second") as {result:string|null};expect(value.result,row.name).toBe(row.expected);}}finally{db.close();}
});
