import {CAS_ADMISSION_V1,casUsageStaleV1,type CasAdmissionV1} from "../⚖️budget/🟦️.ts";
import {readCasUsageHintV1,recordCasMeasurementV1} from "../🧹️collector/🟦️.ts";
import {casUsageV1} from "../🗃️store/📏️usage/🟦️.ts";

/** 📏️ Measures the store again when its usage figure is older than `usageMaximumMilliseconds` (or never taken) and records the measurement where every reader finds it (the admission of the cache server, its blob bound, `repo fleet status`): the cap in force is computed from this figure, so a figure hours behind the real use of a store that other writers fill turns into a cap far below the store and into refused writes (H253: 48.32 GiB believed, 116 GiB held). Answers whether it measured; a failing walk measures nothing and never throws. @see ../⚖️budget/🟦️.ts */
export async function remeasureStaleCasUsageV1(root:string,nowMs:number=Date.now(),measure:(root:string)=>Promise<number>=async path=>(await casUsageV1(path)).bytes,policy:Pick<CasAdmissionV1,"usageMaximumMilliseconds">=CAS_ADMISSION_V1):Promise<boolean>{
 try{
  const hint=await readCasUsageHintV1(root);
  return casUsageStaleV1(hint?.atMs,nowMs,policy)&&await recordCasMeasurementV1(root,await measure(root),nowMs);
 }catch{return false;}
}
