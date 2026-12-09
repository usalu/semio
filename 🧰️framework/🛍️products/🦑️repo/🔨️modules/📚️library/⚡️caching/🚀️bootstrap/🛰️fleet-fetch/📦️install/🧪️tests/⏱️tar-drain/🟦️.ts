/** ⏱️ A tar child that exited while its stream never drains must end the pack with a diagnosis after the drain bound, never wait for ever: this is the shape of a hung install publication that held the build lease with no counter moving. */
import {test,expect} from "bun:test";
import {settleFleetTarFlowV1} from "../../🟦️.ts";

test("a tar that exited but whose stream never drains is refused after the drain bound",async()=>{
 const started=performance.now();
 await expect(settleFleetTarFlowV1(new Promise<void>(()=>{}),Promise.resolve(0),40)).rejects.toThrow();
 expect(performance.now()-started).toBeGreaterThanOrEqual(35);expect(performance.now()-started).toBeLessThan(2000);
});

test("a stream that drains first waits for the exit code and a failing stream fails at once",async()=>{
 expect(await settleFleetTarFlowV1(Promise.resolve(),new Promise<number>(resolve=>setTimeout(()=>resolve(3),20)),40)).toBe(3);
 expect(await settleFleetTarFlowV1(new Promise<void>(resolve=>setTimeout(resolve,20)),Promise.resolve(0),500)).toBe(0);
 await expect(settleFleetTarFlowV1(Promise.reject(new Error("EPIPE")),new Promise<number>(()=>{}),40)).rejects.toThrow("EPIPE");
});
