/** 🍽️ Contract: the `<id>.serve` marker marks a resident service serving exactly when it is neither lent nor serving; the TS and the Rust holder agree with the independent Python oracle on the shared vectors.
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {hostGrantMayServeV1} from "../../🧗️ladder/🟦️.ts";
import fixture from "./🔣️.json";

test("every case equals the vector and the independent Python oracle",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as boolean[];
 fixture.cases.forEach((row,index)=>{expect(hostGrantMayServeV1(row.grant),row.name).toBe(row.serves);expect(oracle[index],row.name).toBe(row.serves);});
});
