/** ⏱️ Concurrent pack progress is paced, monotonic and flushed. */
import {expect,test} from "bun:test";
import {fleetInstallProgressGateV1} from "../../📦️install/🟦️.ts";
import fixture from "./🔣️.json";

test("paced pack progress reports warm units and the final row",async()=>{
 let now=0;const reports:unknown[]=[];
 const gate=fleetInstallProgressGateV1(fixture.intervalMilliseconds,async row=>{reports.push(row);},()=>now);
 for(const step of fixture.steps){now=step.at;await gate.advance({bytes:step.bytes,units:step.units,unitsTotal:step.total});}
 await gate.finish({bytes:10,units:3,unitsTotal:3});
 expect(reports).toEqual(fixture.reports);
});

test("concurrent updates coalesce while a report is in flight and finish waits",async()=>{
 let now=0,release!:()=>void,active=0,maximum=0;const reports:unknown[]=[];
 const gate=fleetInstallProgressGateV1(100,async row=>{active++;maximum=Math.max(active,maximum);reports.push(row);if(reports.length===1)await new Promise<void>(resolve=>{release=resolve;});active--;},()=>now);
 const first=gate.advance({bytes:1,units:0,unitsTotal:2});await Promise.resolve();
 now=200;await gate.advance({bytes:2,units:1,unitsTotal:2});
 const finish=gate.finish({bytes:2,units:2,unitsTotal:2});release();await first;await finish;
 expect(maximum).toBe(1);expect(reports).toEqual([{bytes:1,units:0,unitsTotal:2},{bytes:2,units:2,unitsTotal:2}]);
});

test("a failed report is propagated at finish",async()=>{
 const failure=Error("cancelled");const gate=fleetInstallProgressGateV1(100,async()=>{throw failure;},()=>0);
 await expect(gate.advance({bytes:0,units:0,unitsTotal:1})).rejects.toBe(failure);
 await expect(gate.finish({bytes:0,units:1,unitsTotal:1})).rejects.toBe(failure);
});
