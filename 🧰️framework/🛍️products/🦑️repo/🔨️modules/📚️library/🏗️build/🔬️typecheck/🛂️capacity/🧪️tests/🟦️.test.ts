import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join} from "node:path";
import {test,expect} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import {withTypecheckCompilerCapacityV1} from "../🟦️.ts";

test("compiler grant reaches only the child and is released on every outcome",async()=>{
 let releases=0;
 const preempt=new AbortController();
 const hold=async(options:any,body:any)=>{expect(isAbsolute(options.directory)).toBe(true);expect(options.request.fixedMegabytes).toBe(fixture.expectedMegabytes);try{return await body({environment:{SEMIO_HOST_CAPACITY_GRANT:fixture.grant},preempted:preempt.signal});}finally{releases++;}};
 const original={EXISTING:"yes",SEMIO_HOST_CAPACITY_DIRECTORY:mkdtempSync(join(tmpdir(),"typecheck-capacity-"))},stop=new AbortController();
 await withTypecheckCompilerCapacityV1(original,undefined,async(environment,signal)=>{expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(fixture.grant);expect(signal.aborted).toBe(false);},hold);
 expect(original.EXISTING).toBe("yes");
 await expect(withTypecheckCompilerCapacityV1(original,undefined,async()=>{throw Error("child failed");},hold)).rejects.toThrow("child failed");
 await withTypecheckCompilerCapacityV1(original,stop.signal,async(_environment,signal)=>{stop.abort();expect(signal.aborted).toBe(true);},hold);
 await withTypecheckCompilerCapacityV1(original,undefined,async(_environment,signal)=>{preempt.abort();expect(signal.aborted).toBe(true);},hold);
 await expect(withTypecheckCompilerCapacityV1(original,stop.signal,async()=>{},hold)).rejects.toBeDefined();
 expect(releases).toBe(4);
});

test("caller cancellation while waiting for capacity prevents the compiler from starting",async()=>{
 const stop=new AbortController();
 let starts=0;
 const wait=async(options:any)=>{stop.abort(Error("stop during admission"));options.control.signal.throwIfAborted();throw Error("missing original cancellation");};
 await expect(withTypecheckCompilerCapacityV1({},stop.signal,async()=>{starts++;},wait)).rejects.toThrow("stop during admission");
 expect(starts).toBe(0);
});
