import {expect,test} from "bun:test";
import fixture from "../⌨️command/🗓️scheduler/🧪️tests/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {formatFleetReportV1,selectFleetSectionsV1,summarizeFleetV1,type FleetFactsV1} from "../🟦️.ts";

test("scheduler labels distinguish dispatch from capacity admission in both languages",()=>{
 const snapshot=fixture.snapshot,job=(row:any)=>({...row,waitedSeconds:Math.floor(row.waitedMs/1000),...row.runMs===undefined?{}:{runSeconds:Math.floor(row.runMs/1000)}});
 const scheduler={budgetMegabytes:snapshot.hostBudgetMegabytes,reservedMegabytes:snapshot.reservedMegabytes,running:snapshot.running.map(job),queued:snapshot.queued.map(job),agents:Object.entries(snapshot.perAgentShare).map(([agent,row])=>({agent,running:row.running,queued:row.queued,served:row.served,percent:Math.round(row.share*100)}))};
 for(const language of ["en","de"] as const){
  const facts={...corpus.cases[0]!.facts,scheduler} as unknown as FleetFactsV1,report=summarizeFleetV1(facts,language);
  expect(selectFleetSectionsV1(report,["scheduler"]).sections.scheduler).toBeDefined();
  const lines=formatFleetReportV1(language,report,20,new Set(["scheduler"]));
  for(const prefix of fixture.expected.prefixes[language])expect(lines.some(line=>line.startsWith(prefix)),prefix).toBe(true);
 }
});
