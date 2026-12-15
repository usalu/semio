import {expect,test} from "bun:test";
import vectors from "./🔣️origin-section.json" with {type:"json"};
import fixture from "../../📝️worker-report/🧪️tests/🔣️.json" with {type:"json"};
import {originScopedSectionV1,originScopedSectionsV1,runFleetCliV1} from "../🟦️.ts";
import type {FleetFactsV1} from "../../🟦️.ts";

const facts=fixture as FleetFactsV1,ports={now:()=>facts.atMs,readers:{workers:async()=>({workers:facts.workers}),memory:async()=>({memory:facts.memory})}};

test("a section is accepted with --origin exactly when a reader of the origin feeds it",()=>{
 for(const row of vectors.cases)expect({row,got:originScopedSectionV1(row.section)}).toEqual({row,got:row.accepted});
 expect(originScopedSectionsV1()).toEqual(vectors.cases.filter(row=>row.accepted).map(row=>row.section).sort((left,right)=>originScopedSectionsV1().indexOf(left)-originScopedSectionsV1().indexOf(right)));
});

test("a local section with --origin is refused before any reader runs, in English and in German, and names the sections that do answer",async()=>{
 const output:string[]=[];
 for(const row of vectors.cases.filter(row=>!row.accepted)){
  const error=await runFleetCliV1(facts.workspace,["status","--origin=g1-m02",`--section=${row.section}`,"--json","--language=en"],{},line=>output.push(line),ports).then(()=>undefined,failure=>failure as Error);
  expect(error?.message,row.section).toContain("no origin-scoped observation of the section "+row.section);
  expect(error?.message).toContain("Es gibt keine origin-bezogene Beobachtung des Abschnitts "+row.section);
  expect(error?.message).toContain("workers");
 }
 expect(output).toEqual([]);
});
