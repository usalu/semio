import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createOwnershipProgressCadenceV1,OWNERSHIP_WALK_POLICY_V1} from "../🟦️.ts";
import fixture from "./edge-cadence.json" with {type:"json"};

test("edge progress publishes first, interval and final counts as SQLite agrees",()=>{
 const db=new Database(":memory:");try{
  const oracle=db.query<{value:number},[string,number]>("WITH RECURSIVE input AS (SELECT CAST(key AS INTEGER) n,json_extract(value,'$.at') at,json_extract(value,'$.count') count,coalesce(json_extract(value,'$.final'),0) final FROM json_each(?1)), walk(n,lastAt,lastCount,report) AS (SELECT 0,at,count,1 FROM input WHERE n=0 UNION ALL SELECT i.n,CASE WHEN i.final OR i.at-w.lastAt>=?2 THEN i.at ELSE w.lastAt END,CASE WHEN i.final OR i.at-w.lastAt>=?2 THEN i.count ELSE w.lastCount END,CASE WHEN i.final AND i.count<>w.lastCount OR NOT i.final AND i.at-w.lastAt>=?2 THEN 1 ELSE 0 END FROM walk w JOIN input i ON i.n=w.n+1) SELECT lastCount value FROM walk WHERE report=1 ORDER BY n").all(JSON.stringify(fixture.steps),fixture.interval).map(row=>row.value);
  let now=0;const cadence=createOwnershipProgressCadenceV1(()=>now),actual:number[]=[];for(const row of fixture.steps){now=row.at;const count=cadence.take(row.count,"final" in row&&row.final===true);if(count!==undefined)actual.push(count);}
  expect(OWNERSHIP_WALK_POLICY_V1.advanceMilliseconds).toBe(fixture.interval);expect(actual).toEqual(oracle);expect(actual).toEqual(fixture.expected);expect(cadence.take(210,true)).toBeUndefined();
 }finally{db.close();}
});

test("fast scans retain the final counter without per-batch output",()=>{
 let now=0;const cadence=createOwnershipProgressCadenceV1(()=>now),reports:number[]=[];for(let i=1;i<=1000;i++){now=i;const value=cadence.take(i*64);if(value!==undefined)reports.push(value);}const final=cadence.take(64001,true);if(final!==undefined)reports.push(final);expect(reports[0]).toBe(64);expect(reports.at(-1)).toBe(64001);expect(reports.length).toBeLessThanOrEqual(7);
});
