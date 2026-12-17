import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "../🧪️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.schema.json" with { type: "json" };
import { stableResidentTreeMegabytesV1 } from "../🟦️.ts";

test("resident samples require stable owners and exclude independently priced subtrees", () => {
 expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");
 try{
  for(const row of cases){
   expect(stableResidentTreeMegabytesV1(row.owner,row.excluded,row.before,row.after),row.name).toBe(row.expected);
   if(row.expected===null)continue;
   const result=db.query(`WITH RECURSIVE tree(pid,bytes) AS (
     SELECT json_extract(value,'$.pid'),json_extract(value,'$.rssKilobytes') FROM json_each(?1) WHERE json_extract(value,'$.pid')=?2
     UNION ALL SELECT json_extract(p.value,'$.pid'),json_extract(p.value,'$.rssKilobytes') FROM json_each(?1) p JOIN tree t ON json_extract(p.value,'$.parent')=t.pid
     WHERE json_extract(p.value,'$.pid') NOT IN (SELECT json_extract(value,'$.pid') FROM json_each(?3))) SELECT (sum(bytes)+1023)/1024 AS mb FROM tree`).get(JSON.stringify(row.after),row.owner.pid,JSON.stringify(row.excluded)) as {mb:number};
   expect(result.mb,row.name).toBe(row.expected);
  }
 }finally{db.close();}
});
