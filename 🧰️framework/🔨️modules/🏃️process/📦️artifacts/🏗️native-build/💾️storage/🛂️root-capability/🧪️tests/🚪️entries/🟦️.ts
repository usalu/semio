import {expect,test}from"bun:test";
import {join}from"node:path";
import {nativeStorageLiveRootsV1}from"../../🟦️.ts";
import {retireNativeFixedPlatformV1,retireNativeFixedPlatformWithWriterV1}from"../../../🧱️fixed/🟦️.ts";
import {retireNativeRecomputableCapsuleV1}from"../../../🧹️whole/🟦️.ts";
import {quarantineStrandedNativeRootEntriesV1,removeEmptyNativeReceiverShellV1}from"../../../🧹️cleanup/🎛️command/🐚️shell/🟦️.ts";
import {retireNativePlatformStorageV1}from"../../../🌐️platform/🟦️.ts";
const live=join(nativeStorageLiveRootsV1()[0]!,".cache","b","h64-entry-negative"),any=undefined as never;
const entries:Readonly<Record<string,()=>unknown>>={
 retireNativeFixedPlatformV1:()=>retireNativeFixedPlatformV1({directory:live}as never),
 retireNativeFixedPlatformWithWriterV1:()=>retireNativeFixedPlatformWithWriterV1({directory:live}as never,any,any),
 retireNativeRecomputableCapsuleV1:()=>retireNativeRecomputableCapsuleV1(any,live,any),
 quarantineStrandedNativeRootEntriesV1:()=>quarantineStrandedNativeRootEntriesV1(join(live,"m")),
 removeEmptyNativeReceiverShellV1:()=>removeEmptyNativeReceiverShellV1(live,join(live,"m")),
 retireNativePlatformStorageV1:()=>retireNativePlatformStorageV1({directory:live}as never),
};
test("every destructive storage entry refuses a test-runner call against the live checkout before any other check",async()=>{
 for(const[name,run]of Object.entries(entries)){
  const error=await Promise.resolve().then(run).then(()=>undefined,(reason:unknown)=>reason as{key?:string;code?:string});
  expect(error?.key,name).toBe("process.storage.root-capability-refused");expect(error?.code,name).toBe("refused");
 }
});
