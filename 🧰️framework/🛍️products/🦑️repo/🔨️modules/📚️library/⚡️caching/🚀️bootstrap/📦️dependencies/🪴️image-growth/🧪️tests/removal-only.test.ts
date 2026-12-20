/** 🪴️ Contract: the growth of a dependencies image runs under removal-only access, because the image it cures is by definition over its cap and a metered opening refuses exactly that image (incident of workers m03 and m06: 31991 MiB measured against a 27826 MiB cap, 33665 MiB against 32768 MiB). The same measured tree is refused by the metered port and admitted by the removal-only port, the typed overflow still plans the growth, and the wiring never drops the access.
 * @see ../🟦️.ts
 * @see ../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {createNativeDirectoryMeterV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {removalOnlyNativeStoragePortV1,type NativeStoragePortV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️port/🟦️.ts";
import {concurrentGrowthV1} from "../../🚦️concurrent/🟦️.ts";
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
  expect(found.freeBytes,row.origin).toBe(0);expect(found.neededBytes,row.origin).toBe(row.measured-row.cap);
  const plan=concurrentGrowthV1({capacityBytes:row.cap,freeBytes:found.freeBytes,requiredBytes:found.neededBytes,hostFreeBytes:200*1024**3,hostFloorBytes:20*1024**3});
  expect(plan.kind,row.origin).toBe("grow");if(plan.kind==="grow")expect(plan.toBytes-plan.fromBytes,row.origin).toBeGreaterThanOrEqual(row.measured-row.cap);
 }
});

test("the growth opens its maintenance removal-only and the store opens the reservation through the removal-only port",()=>{
 const growth=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),store=readFileSync(new URL("../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts",import.meta.url),"utf8");
 expect(growth).toContain('},"removal-only");');
 expect(store).toContain('repositoryCacheStoreReservationV1(workspace,id,opened,control,false,removalOnly)');
 expect(store).toContain('access==="removal-only"');
});
