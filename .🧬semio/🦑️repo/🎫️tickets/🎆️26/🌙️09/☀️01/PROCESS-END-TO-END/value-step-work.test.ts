import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🧪️tests/⛽️step-work.json";

test("step-work fixture matches independent schema and SQLite arithmetic",()=>{
 const number={type:"integer",minimum:0};
 const schema={type:"object",additionalProperties:false,required:["turnFuel","rows"],properties:{turnFuel:{type:"integer",minimum:1},rows:{type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["name","copyBytes","capacityBytes","releaseBytes","depth","work"],properties:{name:{type:"string",minLength:1},copyBytes:number,capacityBytes:number,releaseBytes:number,depth:number,work:number}}}}};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try {
  for(const row of fixture.rows){const oracle=db.query("select ?1 + ?2 + 1 as work, (?3 + 1) / 2 as half").get(row.copyBytes,row.depth,fixture.turnFuel) as {work:number,half:number};expect(row.work).toBe(oracle.work);expect(row.work).toBeLessThanOrEqual(oracle.half);}
  expect(fixture.rows.some(row=>row.work===Math.ceil(fixture.turnFuel/2))).toBe(true);
  expect(fixture.rows.some(row=>row.capacityBytes>fixture.turnFuel)).toBe(true);
  expect(fixture.rows.some(row=>row.releaseBytes>fixture.turnFuel)).toBe(true);
 } finally {db.close();}
});
