import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { describeHostReasonV1, hostLightLaneV1 } from "../../🟦️.ts";
import cases from "./🔣️.json";

test("shared light lane cases", () => {
 const database=new Database(":memory:");
 try{
  const occupied=database.query<{held:number;others:number},[string,number]>(`
   WITH active AS (
    SELECT json_extract(value, '$.reservedMegabytes') AS size, COALESCE(json_extract(value, '$.quiet'), 0) AS quiet
    FROM json_each(?) WHERE json_type(value, '$.lentSinceMs') IS NULL
   ), partitioned AS (SELECT size, NOT quiet AND size <= ? AS small FROM active)
   SELECT COALESCE(SUM(size) FILTER (WHERE small), 0) AS held,
          COALESCE(SUM(size) FILTER (WHERE NOT small), 0) AS others FROM partitioned`);
  const room=database.query<{size:number},[number,string,number,number]>(`
   WITH inputs(total, memory) AS (VALUES (?, json(?))), limits AS (
    SELECT total,
           MIN(total, MAX(memory ->> '$.floorMinimumMegabytes', MIN(memory ->> '$.floorMaximumMegabytes', total * (memory ->> '$.floorBasisPoints') / 10000))) AS floorMb,
           CASE WHEN memory ->> '$.interactiveReserveBasisPoints' IS NULL THEN 0 ELSE
             MIN(total, MAX(COALESCE(memory ->> '$.interactiveReserveMinimumMegabytes', 0), MIN(COALESCE(memory ->> '$.interactiveReserveMaximumMegabytes', total), total * (memory ->> '$.interactiveReserveBasisPoints') / 10000))) END AS reserveMb,
           memory ->> '$.budgetBasisPoints' AS budget
    FROM inputs
   ) SELECT MIN(?, MAX(0, MAX(0, total - floorMb - reserveMb) * budget / 10000 - ?)) AS size FROM limits`);
  const order=database.query<{id:string;jobs:number;need:number},[string]>(`
   SELECT json_extract(value, '$.request.id') AS id,
          json_extract(value, '$.request.minimumJobs') AS jobs,
          json_extract(value, '$.request.fixedMegabytes') + json_extract(value, '$.request.perJobMegabytes') * json_extract(value, '$.request.minimumJobs') AS need
   FROM json_each(?) ORDER BY json_extract(value, '$.arrivedAtMs'), id`);
  const fits=database.query<{admit:number},[string,number,number,number,number]>("SELECT ? != 'critical' AND ? <= MIN(?, ? - ?) AS admit");
  const residual=database.query<{available:number},[number,number,number]>("SELECT MAX(0, ? - MAX(0, ? - ?)) AS available");
  for(const row of cases){
   const {megabytes,maximumRequestMegabytes:maximum}=row.policy.lightLane;
   const {availableMegabytes,pressure}=row.host;
   const {held,others}=occupied.get(JSON.stringify(row.ledger),maximum)!;
   const {size}=room.get(row.host.totalMegabytes,JSON.stringify(row.policy.memory),megabytes,others)!;
   const decisions:typeof row.expected.decisions=[];
   let used=held;
   for(const {id,jobs,need} of order.all(JSON.stringify(row.waiters))){
    if(!fits.get(pressure,need,maximum,size,used)!.admit)continue;
    used+=need;
    decisions.push({id,jobs,reservedMegabytes:need,verdict:"admit",reason:"light-lane"});
   }
   const ids=new Set(decisions.map(decision=>decision.id));
   const remaining=row.waiters.map(waiter=>waiter.request.id).filter(id=>!ids.has(id));
   expect({decisions,availableMegabytes:residual.get(availableMegabytes,size,held)!.available,remaining},row.name).toEqual(row.expected);
   const result=hostLightLaneV1(row.policy as never,row.host as never,row.ledger as never,row.waiters as never)!;
   expect(result.decisions as unknown,row.name).toEqual(row.expected.decisions);
   expect(result.host.availableMegabytes,row.name).toBe(row.expected.availableMegabytes);
   expect(result.waiters.map(waiter=>waiter.request.id),row.name).toEqual(row.expected.remaining);
  }
 }finally{database.close();}
});

test("the light lane reason is available in both capacity languages", () => {
 expect(describeHostReasonV1("en","light-lane")).toBe("the reserved memory for small requests is available");
 expect(describeHostReasonV1("de","light-lane")).toBe("der für kleine Anfragen reservierte Speicher ist verfügbar");
});
