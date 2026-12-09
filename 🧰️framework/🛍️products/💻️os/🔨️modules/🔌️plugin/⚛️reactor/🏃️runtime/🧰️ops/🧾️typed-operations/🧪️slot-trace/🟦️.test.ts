import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json";
test("slot trace fixture agrees with independent SQLite decision oracle",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const values=JSON.parse(oracle.stdout);for(const row of fixture.cases)expect(values[row.name]).toEqual(row.steps.map(step=>step.emitted));
});
