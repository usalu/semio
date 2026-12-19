import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {hostSharePlanV1} from "../🟦️.ts";
import cases from "./📄️plan-oracle.json" with {type:"json"};

test("the cache image plan equals the independent Python oracle, vector for vector",()=>{
 const fresh=JSON.parse(spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️plan.py",import.meta.url))],{encoding:"utf8"}).stdout);
 expect(fresh).toEqual(JSON.parse(readFileSync(new URL("./📄️plan-oracle.json",import.meta.url),"utf8")));
 for(const row of cases)expect(hostSharePlanV1({declaredBytes:row.declared,sharePercent:row.percent,hostFreeBytes:row.hostFree,hostFloorBytes:row.hostFloor,minimumBytes:row.minimum}),row.name).toEqual(row.expected as {kind:"sized"|"degraded";bytes:number});
});
