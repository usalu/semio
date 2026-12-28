/** 🚏️ Contract: the answer of `serve` and `rebuild` names where the grant stands; the holder agrees with an independent Python oracle and every answer is one of the schema's names.
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {hostGrantStandingV1} from "../../🧗️ladder/🟦️.ts";
import schema from "../../🧗️ladder/🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("every case equals the vector, the schema and the independent Python oracle",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as string[],named=new Ajv({strict:false}).compile(schema.definitions.GrantStanding);
 fixture.cases.forEach((row,index)=>{const standing=hostGrantStandingV1(row.grant,row.held);expect(standing,row.name).toBe(row.standing as never);expect(oracle[index],row.name).toBe(row.standing);expect(named(standing),row.name).toBe(true);});
});
