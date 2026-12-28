/** 🪴️ Contract: the growth of a dependencies image uses exclusive whole-image access without reserving the store, because the image it cures is by definition over its cap and a metered opening refuses exactly that image (incident of workers m03 and m06: 31991 MiB measured against a 27826 MiB cap, 33665 MiB against 32768 MiB). The same measured tree is refused by the metered port and admitted by the removal-only port, the typed overflow still plans the growth, and the exclusive boundary does not require the metered reservation.
 * @see ../🟦️.ts
 * @see ../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts */
import {expect,test} from "bun:test";
import {AsyncLocalStorage} from "node:async_hooks";
import {loadProductFunctionsV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import {readFileSync} from "node:fs";
import {createNativeDirectoryMeterV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {removalOnlyNativeStoragePortV1,type NativeStoragePortV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️port/🟦️.ts";
import {concurrentGrowthV1,concurrentProtocolV1} from "../../🚦️concurrent/🟦️.ts";
import {javascriptDependencyAdmissionRefusalV1} from "../🟦️.ts";

const MiB=1048576,incidents=[{origin:"m03",cap:27826*MiB,measured:31991*MiB},{origin:"m06",cap:32768*MiB,measured:33665*MiB}];
const portOver=(cap:number,measured:number)=>{const meter=createNativeDirectoryMeterV1({root:"/w/.cache/b/d/m",filesystemBytes:cap-MiB,maximumPhysicalBytes:cap,measure:()=>measured});return{measure:(_backing:unknown,request:{mode:"reserve"|"commit"|"recheck"|"quote"|"reclaim";requestBytes:number})=>meter.admit(request)}as unknown as NativeStoragePortV1;};

test("an image over its cap is refused by the metered port, admitted by the removal-only port, and its overflow plans the growth",async()=>{
 for(const row of incidents){
  const port=portOver(row.cap,row.measured),backing={} as never,control={} as never;
  const refusal=await port.measure!(backing,{mode:"recheck",requestBytes:0},control).then(()=>undefined,error=>error as Error);
  expect(refusal?.name,row.origin).toBe("NativeDirectoryCapacityExceeded");
  await expect(removalOnlyNativeStoragePortV1(port).measure!(backing,{mode:"recheck",requestBytes:0},control),row.origin).resolves.toBeUndefined();
  await expect(removalOnlyNativeStoragePortV1(port).measure!(backing,{mode:"quote",requestBytes:1},control),row.origin).rejects.toThrow("cannot reserve");
  const found=javascriptDependencyAdmissionRefusalV1(refusal)!;
  expect(found.freeBytes,row.origin).toBe(0);expect(found.neededBytes,row.origin).toBe(row.measured-row.cap+concurrentProtocolV1.admission.growth.stepBytes);
  const reserve=await port.measure!(backing,{mode:"reserve",requestBytes:1},control).then(()=>undefined,error=>error as Error);
  expect(javascriptDependencyAdmissionRefusalV1(reserve)?.neededBytes,row.origin).toBe(row.measured-row.cap+1);
  const plan=concurrentGrowthV1({capacityBytes:row.cap,freeBytes:found.freeBytes,requiredBytes:found.neededBytes,hostFreeBytes:200*1024**3,hostFloorBytes:20*1024**3});
  expect(plan.kind,row.origin).toBe("grow");if(plan.kind==="grow")expect(plan.toBytes-plan.fromBytes,row.origin).toBeGreaterThanOrEqual(found.neededBytes);
 }
});

test("growth uses exclusive whole-image custody without a reservation",async()=>{
 const growth=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
 expect(growth).toContain("withRepositoryCacheImageExclusiveV1(");
 const consumerFrames=new AsyncLocalStorage<object>(),originalCacheStores=new AsyncLocalStorage<ReadonlyMap<string,never>>(),control={},steps:string[]=[];
 const image={withExclusiveMaintenance:async(request:{wait:boolean},body:(port:unknown,custody:object)=>Promise<unknown>)=>{expect(request.wait).toBe(true);steps.push("exclusive");return {acquired:true,value:await body(null,{kind:"kernel-ex",control})};},close:async()=>{steps.push("close");}};
 const {withRepositoryCacheImageExclusiveV1}=await loadProductFunctionsV1(new URL("../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts",import.meta.url),["withRepositoryCacheImageExclusiveV1"],{consumerFrames,originalCacheStores,validateJsonSchemaSubset:()=>[],requireIssuedResourceControlInvocationV1:()=>{},callerMachineWorkspaceV1:()=>"/w",repositoryCacheBudgetV1:()=>({}),requireRepositoryCachePartitionV1:()=>({directory:"/w/dependencies"}),withRequestedIssuedResourceControlV1:(current:object,_wait:number,body:(control:object)=>unknown)=>body(current),openRepositoryCachePartitionV1:async()=>{steps.push("open");return image;}});
 const result=await withRepositoryCacheImageExclusiveV1("/w","dependencies",{capabilities:{}},control,{version:1,mode:"queued",maximumWaitMilliseconds:1},async(actual:unknown)=>{expect(actual).toBe(image);steps.push("grow");return true;});
 expect(result).toBe(true);expect(steps).toEqual(["open","exclusive","grow","close"]);
});
