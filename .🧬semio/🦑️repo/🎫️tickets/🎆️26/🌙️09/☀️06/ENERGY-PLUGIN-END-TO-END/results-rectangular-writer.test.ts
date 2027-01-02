import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./results-rectangular-writer.schema.json" with {type:"json"};
import cases from "./results-rectangular-writer.fixture.json" with {type:"json"};
test("only one already-rectangular CSV or HTML table can be borrowed",()=>{
 expect(new Ajv2020().compile(schema)(cases)).toBe(true);
 const db=new Database(":memory:");
 try {
  const query=db.query(`select case when ?1 in (\"csv\",\"html\") and json_array_length(?2)=1 and not exists(select 1 from json_each(?2, \"$[0].widths\") where value != json_extract(?2, \"$[0].columns\")) then 1 else 0 end as borrow`);
  for(const row of cases) expect(query.get(row.format,JSON.stringify(row.tables))).toEqual({borrow:Number(row.borrow)});
 } finally {db.close()}
});
