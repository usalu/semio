import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json";
import schema from "./warden-admission.schema.json";
import warden from "../../../🛡️warden/🧬️schema/🔣️.json";
import {hostWardenHoldsV1,HOST_WARDEN_POLICY_V1} from "../../../🛡️warden/🟦️.ts";

test("the native wardens hold and held-count vectors match an independent SQLite decision",()=>{
 const valid=new Ajv({allowUnionTypes:true}).compile(schema),rules=warden.definitions.Policy.const;
 expect(valid(cases),JSON.stringify(valid.errors)).toBe(true);
 using db=new Database(":memory:",{strict:true});
 const verdict=db.query(`
 WITH facts AS (
  SELECT :need >= :minimum OR EXISTS (SELECT 1 FROM json_each(:operations) WHERE value = :operation) AS monitored,
         EXISTS (SELECT 1 FROM json_each(:uncovered) WHERE value = :pressure) AS uncovered,
         json_extract(:state,'$.atMs') BETWEEN :now - :stale AND :now AS fresh,
         COALESCE(json_array_length(:state,'$.suspended'),0) AS suspended,
         COALESCE(json_extract(:state,'$.flapped'),0) AS flapped
 )
 SELECT CASE WHEN NOT monitored THEN 0
             WHEN COALESCE(fresh,0)=0 THEN uncovered
             WHEN uncovered AND COALESCE(json_extract(:state,'$.mode'),'') <> 'enforce' THEN 1
             WHEN json_extract(:state,'$.hold') = 1 THEN NOT COALESCE(json_extract(:state,'$.level')='guard'
              AND suspended=0 AND json_extract(:state,'$.host.availableMegabytes')-:need >= json_extract(:state,'$.guardMegabytes'),0)
             ELSE 0 END AS hold,
        CASE WHEN fresh THEN suspended + flapped ELSE 0 END AS held
 FROM facts`);
 for(const row of cases){
  const pressure=row.pressure??"normal";
  const result=verdict.get({need:row.need,minimum:rules.holdMinimumMegabytes,operations:JSON.stringify(rules.holdOperations),operation:row.operation,
   uncovered:JSON.stringify(warden.definitions.UncoveredPressure.const),pressure,state:JSON.stringify(row.warden),now:row.now,stale:rules.staleMilliseconds}) as {hold:number;held:number};
  expect({hold:Boolean(result.hold),held:result.held},row.name).toEqual({hold:row.hold,held:row.held});
  if(pressure==="normal"&&row.warden&&row.warden.atMs<=row.now)
   expect(hostWardenHoldsV1(HOST_WARDEN_POLICY_V1,row.warden as Parameters<typeof hostWardenHoldsV1>[1],row.need,row.now,row.operation),row.name).toBe(row.hold);
 }
});
