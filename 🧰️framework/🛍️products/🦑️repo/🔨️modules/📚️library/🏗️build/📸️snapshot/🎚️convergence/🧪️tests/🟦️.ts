import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {snapshotConvergeV1,type SnapshotObservationV1} from "../🟦️.ts";

const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as {outcome:string;used:number}[];

test("every declared case is decided as the fixture and as an independent Python implementation decide it",()=>{
 const mine=fixture.cases.map(row=>snapshotConvergeV1(row.observations as SnapshotObservationV1[],row.attempts));
 expect(mine).toEqual(fixture.cases.map(row=>({outcome:row.outcome,used:row.used})));
 expect(mine).toEqual(oracle);
});

test("the fixture only names declared observations and outcomes",()=>{
 for(const row of fixture.cases){
  expect(schema.definitions.Outcome.enum).toContain(row.outcome);
  for(const observation of row.observations)expect(schema.definitions.Observation.enum).toContain(observation);
 }
});

test("a file that changes on every attempt always ends after the bound",()=>{
 for(let attempts=1;attempts<=16;attempts++){
  const verdict=snapshotConvergeV1(Array.from({length:attempts*3},()=>"moved" as const),attempts);
  expect(verdict).toEqual({outcome:"churned",used:attempts});
 }
});
