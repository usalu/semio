import {test,expect} from "bun:test";
import {retryWasmCargoOnTempfailV1} from "../🟦️.ts";
import {ADMISSION_BOUNDS_V1} from "../../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";

const waiting=["error: could not compile `a` (lib)","  process didn't exit successfully: `rustc a` (exit status: 75)",`${ADMISSION_BOUNDS_V1.tempfailTag}NOT RUN (capacity, retry later): parent memory wait limit reached for a`];

test("a Wasm Cargo step that failed only on waiting units runs again after a pause and keeps its result",async()=>{
 let runs=0;const waits:number[]=[],reports:string[]=[],lane=Error("full");
 const settled=await retryWasmCargoOnTempfailV1(async seen=>{runs++;if(runs<3){waiting.forEach(seen);throw Error("cargo failed");}return lane;},{signal:new AbortController().signal,wait:async ms=>{waits.push(ms);},report:text=>reports.push(text)});
 expect({runs,waits,settled}).toEqual({runs:3,waits:[ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds,ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds*2],settled:lane});
 expect(reports.length).toBe(2);expect(reports.every(text=>text.includes(" / "))).toBe(true);
});

test("another failure, a cancellation and the exhausted budget end the Wasm Cargo step with the last error",async()=>{
 let runs=0;const signal=new AbortController().signal,broken=Error("compiler error");
 await expect(retryWasmCargoOnTempfailV1(async seen=>{runs++;waiting.forEach(seen);seen("error[E0425]: cannot find value `x` in this scope");throw broken;},{signal,wait:async()=>undefined})).rejects.toBe(broken);
 expect(runs).toBe(1);
 let clock=0;runs=0;const spent=Error("still waiting");
 await expect(retryWasmCargoOnTempfailV1(async seen=>{runs++;clock+=ADMISSION_BOUNDS_V1.queueMilliseconds;waiting.forEach(seen);throw spent;},{signal,wait:async()=>undefined,now:()=>clock})).rejects.toBe(spent);
 expect(runs).toBe(1);
 const stop=new AbortController();runs=0;
 await expect(retryWasmCargoOnTempfailV1(async seen=>{runs++;waiting.forEach(seen);throw spent;},{signal:stop.signal,wait:async()=>{stop.abort();}})).rejects.toBeDefined();
 expect(runs).toBe(1);
});
