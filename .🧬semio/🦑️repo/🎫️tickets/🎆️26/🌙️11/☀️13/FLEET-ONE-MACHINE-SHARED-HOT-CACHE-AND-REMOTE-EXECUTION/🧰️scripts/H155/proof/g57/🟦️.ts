/** 🪢️ Contract: a running graph plan that asks to grow is not queued again behind the new requests of its own process: its retained growth takes the best class and the earliest time of its first queue and of those requests, and the whole order equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {orderHostWaitersV1,type HostWaiterV1} from "../g8/🟦️.ts";
import fixture from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪢️own-pid-growth/🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,string[]>;})();
type Row={id:string;pid:number;priority:string;arrived:number;grow?:boolean;retain?:boolean;queuedSince?:number};
const waiter=(row:Row):HostWaiterV1=>({request:{id:row.id,operation:"graph-plan",priority:row.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1,...row.retain?{retainReservation:true}:{},...row.queuedSince===undefined?{}:{queuedSinceMs:row.queuedSince}},arrivedAtMs:row.arrived,pid:row.pid,...row.grow?{grow:true}:{}}) as HostWaiterV1;

for(const item of fixture.cases)test(`order: ${item.name} equals the oracle`,()=>{
 expect(orderHostWaitersV1((item.waiters as Row[]).map(waiter)).map(row=>row.request.id)).toEqual(expected[item.name]!);
});

test("the cases that matter are fixed in words: first before its own process's new request, behind an older request of another process",()=>{
 expect(expected["growth of a running plan before the new request of its own process"]).toEqual(["grow","new"]);
 expect(expected["growth does not pass the requests of another process that arrived before it queued"]).toEqual(["other","grow","new"]);
 expect(expected["a growth that does not retain its reservation stays behind every new request"]).toEqual(["new","grow"]);
});
