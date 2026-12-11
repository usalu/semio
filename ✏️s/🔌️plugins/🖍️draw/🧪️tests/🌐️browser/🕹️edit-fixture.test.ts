import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🕹️edit.json" with {type:"json"};
import {editWorkload} from "./🕹️edit-fixture.mjs";

test("editable grids have the independent expected geometry",()=>{
 const schema={type:"object",required:["version","counts","spacing","fill","tolerance","radius","nudge","undo","pages"],additionalProperties:false,properties:{version:{const:1},counts:{type:"array",minItems:1,items:{type:"object",required:["columns","rows"],additionalProperties:false,properties:{columns:{type:"integer",minimum:1},rows:{type:"integer",minimum:1}}}},spacing:{type:"integer",minimum:22},fill:{type:"array",minItems:3,maxItems:3,items:{type:"integer",minimum:0,maximum:255}},tolerance:{type:"integer",minimum:0,maximum:32},radius:{const:1},nudge:{const:"Shift+ArrowRight"},undo:{const:"z"},pages:{const:1}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{for(const row of fixture.counts){const actual=editWorkload(row,fixture.spacing),oracle=db.query("select ?1 * ?2 as count, ?1 * ?3 as width, ?2 * ?3 as height").get(row.columns,row.rows,fixture.spacing) as {count:number;width:number;height:number};expect(actual.count).toBe(oracle.count);expect(actual.width).toBe(oracle.width);expect(actual.height).toBe(oracle.height);expect([...actual.svg.matchAll(/<rect /g)].length).toBe(oracle.count);expect(actual.svg).toContain(`viewBox="0 0 ${oracle.width} ${oracle.height}"`);}}finally{db.close();}
});
