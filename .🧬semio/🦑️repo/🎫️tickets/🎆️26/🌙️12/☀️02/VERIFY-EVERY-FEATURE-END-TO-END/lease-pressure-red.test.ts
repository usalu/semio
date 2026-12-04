import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./lease-pressure-cases.json";
import {resourceLeaseSweepModeV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/♻️retirement/🧹️sweep/🟦️.ts";

test("lease budget and physical floor independently decide pressure",()=>{
 const database=new Database(":memory:");try{for(const row of cases.cases){const expected=database.query("select ?1 is null or ?3 is null or ?1 < ?2 or ?3 < ?4 as pressure").get(row.localFree,cases.localFreeThreshold,row.hostAvailable,cases.hostFloorBytes) as {pressure:number};expect(Boolean(expected.pressure),row.name).toBe(row.pressure);expect(resourceLeaseSweepModeV1(row.localFree??undefined,row.hostAvailable).pressure,row.name).toBe(row.pressure);}}finally{database.close();}
});
