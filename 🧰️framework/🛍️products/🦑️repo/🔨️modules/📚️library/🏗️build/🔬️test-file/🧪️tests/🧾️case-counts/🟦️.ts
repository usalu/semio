import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import rows from "./🧫️counts.json";
import {testFileCaseCountsV1} from "../../🟦️.ts";

test("the public exact case reports the owner’s scenario counts",()=>{
 for(const row of rows){
  const counts=testFileCaseCountsV1(row.line);
  expect(counts?[counts.pass,counts.fail]:null).toEqual(row.expected);
 }
});

test("SQLite independently totals the exact-case scenario outcomes",()=>{
 const db=new Database(":memory:");
 try{
  const sum=db.query<{pass:number;fail:number},[string]>(`
   WITH totals AS (SELECT value ->> '$.passed' AS pass, value ->> '$.failed' AS failed,
     value ->> '$.errored' AS errored, value ->> '$.executed' AS executed,
     value ->> '$.level' AS level, value ->> '$.cases' AS cases FROM (SELECT ? AS value))
   SELECT CAST(pass AS INTEGER) AS pass, failed + errored AS fail FROM totals
   WHERE level='quick' AND cases='1' AND pass+failed+errored=CAST(executed AS INTEGER)
     AND CAST(executed AS INTEGER) BETWEEN 0 AND 9007199254740991
  `);
  for(const row of rows){
   const fields=Object.fromEntries(row.line.split(" ").slice(1).map(token=>token.split("=")));
   const result=sum.get(JSON.stringify(fields));
   expect(result?[result.pass,result.fail]:null).toEqual(row.expected);
  }
 }finally{db.close();}
});
