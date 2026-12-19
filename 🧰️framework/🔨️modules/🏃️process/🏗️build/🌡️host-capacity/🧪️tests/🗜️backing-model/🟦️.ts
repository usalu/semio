/** 🗜️ Contract: the gate and the memory warden read one memory model, the backing-store pressure (compressed memory plus swap in use, `hostBackingPressureMegabytesV1`). Admission with `pressureCharge.backingBasisPoints` set to the warden's own guard share counts the backing above it as occupied, so a sample that the warden reads at depth 1 or more is charged at the gate and a quiet sample is not. The charge equals the independent Python oracle; the Rust twin reads the same vectors.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostBackingPressureMegabytesV1`, `admissionHostV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {admissionHostV1,hostBackingPressureMegabytesV1,readHostCapacityPolicyV1,type HostSampleV1} from "../../📏️decision/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,ownershipHostWardenV1,swapDepthHostWardenV1} from "../../🛡️warden/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import vectors from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const rows=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {name:string;compressed:number;swap:number;backing:number;share:number;excess:number;taken:number}[];})();
const policy=readHostCapacityPolicyV1({...shipped.hostCapacity,memory:{...shipped.hostCapacity.memory,pressureCharge:{...shipped.hostCapacity.memory.pressureCharge,backingBasisPoints:HOST_WARDEN_POLICY_V1.swapUsedGuardBasisPoints}}} as never);

test("the gate charges the backing pressure above the warden's guard share and the warden reads the same sums",()=>{
 expect(rows.length).toBe(vectors.cases.length);
 for(const row of rows){
  const host={version:1,atMs:1,platform:"darwin",cores:10,totalMegabytes:vectors.total,availableMegabytes:vectors.available,pressure:"normal",swapUsedMegabytes:row.swap,swapOutMegabytesPerSecond:100,compressedMegabytes:row.compressed,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1;
  expect(hostBackingPressureMegabytesV1(host),row.name).toBe(row.backing);
  expect(ownershipHostWardenV1({compressedMegabytes:row.compressed,swapUsedMegabytes:row.swap,compressedOwnedMegabytes:null}).backingMegabytes,row.name).toBe(row.backing);
  expect(vectors.available-admissionHostV1(policy,host).availableMegabytes,row.name).toBe(row.taken);
  const warden={totalMegabytes:vectors.total,availableMegabytes:vectors.available,swapUsedMegabytes:row.swap,swapOutMegabytesPerSecond:100,compressedMegabytes:row.compressed,compressedOwnedMegabytes:null,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null,swapFileMegabytes:null,compressedGrowthMegabytesPerMinute:null};
  const depth=swapDepthHostWardenV1(HOST_WARDEN_POLICY_V1,warden as never).depth;
  expect(row.excess>0,`${row.name}: the gate counts an excess exactly where the warden reads depth ${depth}`).toBe(depth>0);
 }
});
