/** 🎁️ Contract: the heap threshold of a slice worker is the declared share of the memory it was granted, and only without a grant the share of the host. The expected thresholds come from an independent CPython model of the same policy.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {SLICE_RECYCLE_POLICY_V1,sliceRecycleEnvironmentV1,sliceRecycleHeapMegabytesV1} from "../../🟨️.mjs";
import cases from "./🧫️fixtures/🔣️.json";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));

test("the recycle threshold equals the independent model for every grant and host",()=>{
 const done=Bun.spawnSync([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({policy:SLICE_RECYCLE_POLICY_V1,cases}))});
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(done.stdout)) as number[];
 cases.forEach((row,index)=>{
  const {granted,host}=row as {granted?:number;host?:number},need=granted===undefined?undefined:{grantMegabytes:granted};
  expect(sliceRecycleHeapMegabytesV1(host,SLICE_RECYCLE_POLICY_V1,need),JSON.stringify(row)).toBe(expected[index]!);
  expect(sliceRecycleEnvironmentV1(undefined,SLICE_RECYCLE_POLICY_V1,host,need)[SLICE_RECYCLE_POLICY_V1.heapEnvironment]).toBe(String(expected[index]));
 });
 expect(sliceRecycleHeapMegabytesV1(16384,SLICE_RECYCLE_POLICY_V1,{grantMegabytes:4096}),"a larger grant raises the threshold above the tenth of the host").toBeGreaterThan(sliceRecycleHeapMegabytesV1(16384));
});
