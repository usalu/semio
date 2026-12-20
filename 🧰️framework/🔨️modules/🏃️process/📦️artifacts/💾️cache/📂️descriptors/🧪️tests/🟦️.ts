import{expect,test}from"bun:test";
import{assertNativeCacheDescriptorCustodyV1,NativeCompilerForeignDescriptorErrorV1,observeNativeCompilerCensusV1,observeNativeSelectedCensusV1}from"../🟦️.ts";
const bystander=()=>new Error("Exact own selected Native process required {\"command\":\"Finder\"}");
test("a census refused only by a bystander's transient descriptor is repeated until it passes, any other refusal ends it at once",async()=>{
 const signal=new AbortController().signal;let calls=0;
 expect(await observeNativeSelectedCensusV1(async()=>{if(++calls<3)throw bystander();},6,5,signal)).toBe(3);
 calls=0;await expect(observeNativeSelectedCensusV1(async()=>{calls++;throw bystander();},4,5,signal)).rejects.toThrow("Exact own selected Native process required");expect(calls).toBe(4);
 calls=0;await expect(observeNativeSelectedCensusV1(async()=>{calls++;throw new Error("Complete compiler descriptor inventory required");},4,5,signal)).rejects.toThrow("Complete compiler");expect(calls).toBe(1);
});
test("cancellation interrupts the backoff",async()=>{
 const controller=new AbortController();const run=observeNativeSelectedCensusV1(async()=>{throw bystander();},6,60000,controller.signal);setTimeout(()=>controller.abort(Error("cancelled")),20);await expect(run).rejects.toThrow("cancelled");
});
const foreign=()=>{try{assertNativeCacheDescriptorCustodyV1({status:0,signal:null,reason:"exit",stdout:"p100\nf3\nn/r/cache/guard\np200\nf4\nn/r/cache/x/foreign\n",stderr:""},"/r/cache",{pid:100,paths:["/r/cache/guard"]},"newline-pn");}catch(error){return error;}throw Error("A foreign holder must be refused");};
test("a foreign holder is a typed refusal that keeps the readable message and the bounded identity",()=>{
 const error=foreign();expect(error).toBeInstanceOf(NativeCompilerForeignDescriptorErrorV1);expect((error as NativeCompilerForeignDescriptorErrorV1).diagnostic).toEqual({version:1,kind:"compiler-descriptor",expectedPid:100,observedPid:200,path:"/r/cache/x/foreign",pathTruncated:false,guardPath:false});
 expect((error as Error).stack).toContain("Compiler store has foreign open descriptors ");
});
test("a compiler census waits for a closing holder, still refuses a lasting one at once after the attempts and leaves other refusals final",async()=>{
 const signal=new AbortController().signal;let calls=0;
 expect(await observeNativeCompilerCensusV1(async()=>{if(++calls<4)throw foreign();},signal,6,1)).toBe(4);
 calls=0;await expect(observeNativeCompilerCensusV1(async()=>{calls++;throw foreign();},signal,3,1)).rejects.toBeInstanceOf(NativeCompilerForeignDescriptorErrorV1);expect(calls).toBe(3);
 calls=0;await expect(observeNativeCompilerCensusV1(async()=>{calls++;throw Error("Complete compiler descriptor inventory required");},signal,3,1)).rejects.toThrow("Complete compiler");expect(calls).toBe(1);
 const controller=new AbortController(),run=observeNativeCompilerCensusV1(async()=>{throw foreign();},controller.signal,6,60000);setTimeout(()=>controller.abort(Error("cancelled")),20);await expect(run).rejects.toThrow("cancelled");
});
