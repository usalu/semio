import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./claimed-gate.json";

test("claimed gate vectors describe both orderings and retry", () => {
 const validate = new Ajv().compile({type:"array",minItems:2,maxItems:2,items:{type:"object",additionalProperties:false,required:["owner","contender","whileHeld","afterRelease"],properties:{owner:{enum:["publication","retirement"]},contender:{enum:["publication","retirement"]},whileHeld:{const:"retry"},afterRelease:{const:"admit"}}}});
 expect(validate(rows),JSON.stringify(validate.errors)).toBe(true);
 expect(rows.map(row=>[row.owner,row.contender])).toEqual([["publication","retirement"],["retirement","publication"]]);
});
