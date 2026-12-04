import {expect,test} from "bun:test";
import Ajv from "ajv";
import {editWitnessCompleteV1} from "../🟦️.ts";
import rows from "./📋️edit-witness.json";
test("edit witness requires all ordered checkpoints in the original document scope",()=>{
 const schema={type:"array",minItems:4,items:{type:"object",required:["stages","pass"],properties:{stages:{type:"array"},pass:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,rows)).toBe(true);
 for(const row of rows)expect(editWitnessCompleteV1(row.stages,"space","doc")).toBe(row.pass);
});
