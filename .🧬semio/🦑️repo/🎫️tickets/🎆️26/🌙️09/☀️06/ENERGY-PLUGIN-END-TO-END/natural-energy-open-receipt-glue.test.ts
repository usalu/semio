import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./natural-energy-open-receipt-glue.schema.json" with {type:"json"};
import cases from "./natural-energy-open-receipt-glue.fixture.json" with {type:"json"};
test("decision preserves Source and accepted receipt until its paid move", () => {
 expect(new Ajv2020().compile(schema)(cases)).toBe(true);
 const db=new Database(":memory:");
 try {
  const query=db.query(`select case when ?1=0 then \"refuse\" when ?5=1 then \"existing\" when ?2=0 then \"unaccepted\" when ?3=0 then \"yield\" when ?4=1 then \"cancel\" else \"selected\" end as expected, case when ?1=1 and ?2=1 and ?3=1 and ?4=0 and ?5=0 then 1 else 0 end as copies`);
  for(const row of cases) expect(query.get(...[row.source,row.receipt,row.funded,row.cancelled,row.occupied].map(Number))).toEqual({expected:row.expected,copies:row.copies});
 } finally {db.close()}
});
