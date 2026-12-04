import {expect,test} from "bun:test";
import Ajv from "ajv";
import {reconnectWitnessCompleteV1} from "../🟦️.ts";
import cases from "../🧫️fixtures/🔌️reconnect.json";

test("reconnect witness requires ordered receipts from the same artifact",()=>{
 const schema={type:"array",minItems:4,items:{type:"object",required:["rows","pass"],properties:{rows:{type:"array"},pass:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases)expect(reconnectWitnessCompleteV1(row.rows,"s","d")).toBe(row.pass);
});
