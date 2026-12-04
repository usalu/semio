import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {protectedArtifactPhysicalReadCheckpointV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("bounded physical read observations preserve authority on the fast path and at settlement",()=>{
 const db=new Database(":memory:"),policy=schema.definitions.PhysicalReadCheckpoint.const;
 try{for(const row of fixture.cases){
  const terminal=row.count+1,done=row.failAt??terminal+1;
  const expected=db.query(`WITH RECURSIVE
   steps(step) AS (SELECT 1 UNION ALL SELECT step+1 FROM steps WHERE step<?2),
   facts(step, time) AS (SELECT step,coalesce(json_extract(?1,'$['||(step-1)||']'),0) FROM steps),
   observations(step,time,prior_step,prior_time,observed) AS (
    SELECT 1,time,1,time,1 FROM facts WHERE step=1 AND step<?3
    UNION ALL SELECT f.step,f.time,
     CASE WHEN f.step-o.prior_step>=?4 OR f.time-o.prior_time>=?5 THEN f.step ELSE o.prior_step END,
     CASE WHEN f.step-o.prior_step>=?4 OR f.time-o.prior_time>=?5 THEN f.time ELSE o.prior_time END,
     f.step-o.prior_step>=?4 OR f.time-o.prior_time>=?5
    FROM facts f JOIN observations o ON f.step=o.step+1 WHERE f.step<?3
   ) SELECT step FROM observations WHERE observed UNION ALL SELECT ?2+1 WHERE ?2+1<?3`).all(JSON.stringify(row.times),row.count,done,policy.maximumChecks,policy.maximumMilliseconds) as {step:number}[];
  expect(expected.map(({step})=>step),row.id).toEqual(row.observations);
  let step=0;
  const seen:number[]=[],lost=Error("retained writer closed"),checkpoint=protectedArtifactPhysicalReadCheckpointV1(()=>{if(++step===row.failAt)throw lost;},()=>{seen.push(step);},()=>row.times[step-1]??0);
  const run=()=>{for(let index=0;index<row.count;index++)checkpoint.check();checkpoint.settle();};
  if(row.failAt===null)run();else expect(run,row.id).toThrow(lost);
  expect(seen,row.id).toEqual(row.observations);
  expect(step,row.id).toBe(row.failAt??terminal);
 }}finally{db.close();}
});
