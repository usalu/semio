import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import cases from "../../🧪️names.json" with {type:"json"};
import {resolveWorkerNameV1,workerNamesTextV1} from "../../🟦️.ts";

test("every named-worker case resolves as the fixture states",()=>{
 for(const row of cases)expect([row.id,resolveWorkerNameV1(row.requested,row.known)]).toEqual([row.id,row.resolved]);
});

test("the Python oracle resolves every case identically",()=>{
 const run=spawnSync("python3",[join(import.meta.dir,"..","..","🐍️names.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.status).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(cases.map(row=>resolveWorkerNameV1(row.requested,row.known)));
});

test("the known workers are named sorted in both languages",()=>{
 expect(workerNamesTextV1(["g1-m12","g1-m03"],"en")).toBe("Known workers: g1-m03, g1-m12");
 expect(workerNamesTextV1(["g1-m12","g1-m03"],"de")).toBe("Bekannte Rechner: g1-m03, g1-m12");
});
