import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./🔎️direct-export.json";
import schema from "./🔎️direct-export.schema.json";

test("direct geometry selection follows the independent relational oracle",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 using db=new Database(":memory:");
 const sql="select case when ((?1='preview' and ?2=1) or (?1='export' and ?3=1)) and ?4=1 and length(?5)>0 and ?6 in ('geometry','vertex','edge','face','shell') and length(?7)>0 and (?1='export' or ?8=1) then 'selected' else 'fallback' end as value";
 for(const row of fixture.cases){const got=db.query(sql).get(row.mode,row.previews,row.exports,row.wires,row.port,row.schema,row.handle,row.sameInput?1:0) as {value:string};expect(got.value).toBe(row.expected)}
});
