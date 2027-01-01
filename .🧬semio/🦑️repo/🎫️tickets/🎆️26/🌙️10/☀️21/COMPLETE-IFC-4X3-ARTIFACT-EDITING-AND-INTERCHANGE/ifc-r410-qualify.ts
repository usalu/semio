/** 🧾 Qualifies the localized native snapshot progress path with inherited editor coverage. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {pin as priorPin,slices as previousSlices} from "./ifc-r409-qualify.ts";
import {snapshotTransferProgressUpdates} from "./ifc-r410-snapshot-transfer-progress.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r410-auth");
export const pin="333214c6ed7f4a448c823ce7db236bba080c50d6c857f0fa7ee9d987c797c127";
export const prior=priorPin;
export const sourcePin="5589bfc4436076fba2b6af9569edfcb73b1fa80757af452f5752dfac6d8eb8d1";
export const slices=previousSlices.map(row=>({...row,files:[
 row.engine==="native"?"ifc-snapshot-transfer-progress-worker.test.ts":"ifc-snapshot-transfer-progress-browser.test.ts",
 ...row.files,
]}));
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r410",program:import.meta.path,candidate,pin,prior,sourcePin,slices,
 readUpdates:async()=>(await snapshotTransferProgressUpdates()).delta,
});
export {fingerprint};
if(import.meta.main)await run();
