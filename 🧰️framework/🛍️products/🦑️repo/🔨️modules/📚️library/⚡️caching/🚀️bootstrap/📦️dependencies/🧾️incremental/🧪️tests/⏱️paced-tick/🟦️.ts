/** ⏱️ The ledger verification asks for a tick every few directories; the paced tick turns that into progress by elapsed time: no turn before the interval, one turn per interval, and the next one spaced by the cost of the last. */
import {test,expect} from "bun:test";
import {pacedIncrementalTickV1} from "../../🟦️.ts";

test("a paced tick runs its turn only after the interval and spaces turns by the cost of the previous one",async()=>{
 let turns=0;const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
 const tick=pacedIncrementalTickV1({progressIntervalMilliseconds:40,turnOverheadRatio:4},async()=>{turns++;await sleep(20);});
 for(let work=0;work<1000;work++)await tick(work);expect(turns,"nothing is due inside the first interval").toBe(0);
 await sleep(45);await tick(1);expect(turns).toBe(1);
 await sleep(45);await tick(2);expect(turns,"a turn that cost 20 ms keeps the next one 80 ms away").toBe(1);
 await sleep(50);await tick(3);expect(turns).toBe(2);
});

test("a paced tick with a zero interval turns at every tick",async()=>{
 let turns=0;const tick=pacedIncrementalTickV1({progressIntervalMilliseconds:0,turnOverheadRatio:0},async()=>{turns++;});
 for(let work=0;work<5;work++)await tick(work);expect(turns).toBe(5);
});
