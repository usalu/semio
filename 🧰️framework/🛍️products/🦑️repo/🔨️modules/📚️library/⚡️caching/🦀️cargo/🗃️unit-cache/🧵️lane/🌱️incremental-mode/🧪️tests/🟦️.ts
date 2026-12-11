import {expect,test} from "bun:test";
import {laneIncrementalEnvironmentV1,lanePurposeOfCargoV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Row={name:string;subcommand?:string;variable:string;value:string};

for(const row of fixture.rows as Row[])test(row.name,()=>{expect(laneIncrementalEnvironmentV1(lanePurposeOfCargoV1(row.subcommand))).toEqual({[row.variable]:row.value});});
