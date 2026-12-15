/** 🥇️ Contract: a unit that was refused once and asks again keeps its place: it is ordered before every unit that has not yet waited a full round, oldest first ask first; the others keep the old law. The vectors are shared with the Rust retry budget and an independent Python oracle.
 * @see ../../🟦️.ts (`admissionOrderV1`)
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {join} from "node:path";
import {admissionOrderV1,type AdmissionWaiterV1} from "../../🟦️.ts";
import vectors from "./🔣️.json";

const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]).stdout.toString()) as {order:Record<string,string[]>};

for(const row of vectors.order)test(`keep your place: ${row.name}`,()=>{
 const waiters=row.waiters.map(waiter=>({...waiter,expectedWallMs:null}) as AdmissionWaiterV1&{id:string});
 const order=admissionOrderV1(waiters,row.nowMs,vectors.agedAfterMilliseconds).map(waiter=>(waiter as unknown as {id:string}).id);
 expect(order).toEqual(row.expected);
 expect(oracle.order[row.name]).toEqual(row.expected);
});
