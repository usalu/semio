import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {baseGuardVerdictV1,setPlanV1,setVerdictV1} from "./atm-tiers.ts";
const fixture=JSON.parse(readFileSync(new URL("./atm-vectors.json",import.meta.url),"utf8")),policy={...fixture.policy};
for(const row of fixture.baseGuards)test(`base guard: ${row.name}`,()=>expect(baseGuardVerdictV1(row.local,row.applied,row.base,row.incoming,row.relation,row.published,row.staleTree)).toBe(row.verdict));
for(const row of fixture.setVerdicts)test(`set verdict: ${row.name}`,()=>expect(setVerdictV1(row,policy)).toBe(row.verdict));
for(const row of fixture.setPlans)test(`set plan: ${row.name}`,()=>expect(setPlanV1(row.files,policy)).toEqual({sets:row.sets,unmarked:row.unmarked}));
