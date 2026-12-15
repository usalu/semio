import {expect,test} from "bun:test";
import {join} from "node:path";
import vectors from "./vectors.json";
import {admissionOrderKeepingPlaceV1,retryBudgetStartV1} from "./keep-place.ts";

const here=import.meta.dir,oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"oracle.py"),join(here,"vectors.json")]).stdout.toString()) as {order:Record<string,string[]>;budget:Record<string,number>};

for(const row of vectors.order)test(`keep your place: ${row.name}`,()=>{
 const order=admissionOrderKeepingPlaceV1(row.waiters,row.nowMs,vectors.agedAfterMilliseconds).map(waiter=>(waiter as {id:string}).id);
 expect(order).toEqual(row.expected);
 expect(oracle.order[row.name]).toEqual(row.expected);
});

for(const row of vectors.budget)test(`retry budget from the last progress: ${row.name}`,()=>{
 expect(retryBudgetStartV1(row)).toBe(row.expectedBeganMs);
 expect(oracle.budget[row.name]).toBe(row.expectedBeganMs);
});
