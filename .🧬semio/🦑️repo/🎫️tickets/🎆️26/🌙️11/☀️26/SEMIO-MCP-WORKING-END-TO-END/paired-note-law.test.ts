import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import law from "./paired-note-law.json";

test("paired cold prepare accepts only unchanged success or settled budget cancellation",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:1,items:{type:"object",required:["outcome","pairUnchanged","cancelled","accepted"],additionalProperties:false,properties:{outcome:{type:"string"},pairUnchanged:{type:"boolean"},cancelled:{type:"boolean"},accepted:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,law)).toBe(true);
 const db=new Database(":memory:");try{for(const row of law.cases){const got=db.query("SELECT (?1 AND (?2='ok' OR (?2='BUDGET_EXCEEDED' AND ?3))) AS accepted").get(Number(row.pairUnchanged),row.outcome,Number(row.cancelled));expect(got).toEqual({accepted:Number(row.accepted)});}}finally{db.close()}
});
