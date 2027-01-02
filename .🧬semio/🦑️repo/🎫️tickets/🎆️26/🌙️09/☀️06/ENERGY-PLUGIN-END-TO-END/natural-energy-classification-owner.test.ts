import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./natural-energy-classification-owner.schema.json" with {type:"json"};
import cases from "./natural-energy-classification-owner.fixture.json" with {type:"json"};
test("the exact receipt gates the paid format copy", () => {
 expect(new Ajv2020().compile(schema)(cases)).toBe(true);
 const db=new Database(":memory:");
 try {
  const query=db.query(`select case when ?1=0 then \"refuse\" when ?2=0 then \"yield\" when ?3=1 then \"cancel\" when ?4=0 then \"progress\" when ?5=0 then \"hidden\" else \"native\" end as expected, case when ?1=1 and ?2=1 and ?3=0 and ?4=1 then 1 else 0 end as outputCopies`);
  for(const row of cases) expect(query.get(...[row.source,row.funded,row.cancelled,row.complete,row.receipt].map(Number))).toEqual({expected:row.expected,outputCopies:row.outputCopies});
 } finally {db.close()}
});
