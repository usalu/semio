import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "./cases.json";
import remoteCases from "./remote-phases.json";
import {remoteWorkerDurationV1,unitNativeFinalCostKeyV1,unitNativeRemoteCostKeyV1} from "../../🪪️profile/🟦️.ts";
import {readUnitCostV1,writeUnitCostV1} from "../../🚦️admission/🟦️.ts";
import {readRemoteFinalCostV1,recordRemoteFinalCostV1} from "../../⏱️remote-cost/🟦️.ts";
import {remoteExecutionPhasesOfMetadataV1} from "../../../🟦️.ts";
import {offloadDeadlineMillisecondsV1} from "../../📐️policy/🟦️.ts";

test("native final cost is isolated from its same-name library",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cost-scope-"));
 try{
  for(const row of cases)expect(unitNativeFinalCostKeyV1("same",row.args,row.primary)!==undefined).toBe(row.scoped);
  const key=unitNativeFinalCostKeyV1("same",cases[0]!.args,true)!;
  writeUnitCostV1(root,"same",1349);
  expect(readUnitCostV1(root,key)).toBeUndefined();
  expect(offloadDeadlineMillisecondsV1(readUnitCostV1(root,key),true)).toBe(1200000);
  writeUnitCostV1(root,key,45000);
  expect(readUnitCostV1(root,"same")).toBe(1349);
  expect(offloadDeadlineMillisecondsV1(readUnitCostV1(root,key),true)).toBe(90000);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("remote native final learns a full worker phase without local or cached contamination",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"remote-cost-"));
 try{
  const args=cases[0]!.args,local=unitNativeFinalCostKeyV1("same",args,true)!,remote=unitNativeRemoteCostKeyV1("same",args,true)!;
  expect(remote).not.toBe(local);
  writeUnitCostV1(root,local,6058);
  for(const row of remoteCases){
   const phases=row.worker===null?undefined:{workerMilliseconds:row.worker,fetchMilliseconds:row.fetch!,executeMilliseconds:row.run!,uploadMilliseconds:row.upload!};
   const sample=remoteWorkerDurationV1(phases,row.cached);
   expect(sample??null).toBe(row.expected);
   expect(offloadDeadlineMillisecondsV1(sample,true)).toBe(row.deadline);
  }
  expect(readRemoteFinalCostV1(root,remote)).toBeUndefined();
  recordRemoteFinalCostV1(root,remote,{workerMilliseconds:52661,fetchMilliseconds:46222,executeMilliseconds:6058,uploadMilliseconds:177},true);
  expect(readRemoteFinalCostV1(root,remote)).toBeUndefined();
  recordRemoteFinalCostV1(root,remote,{workerMilliseconds:52661,fetchMilliseconds:46222,executeMilliseconds:6058,uploadMilliseconds:177},false);
  expect(readUnitCostV1(root,local)).toBe(6058);
  expect(readRemoteFinalCostV1(root,remote)).toBe(52661);
  for(const row of cases)expect(unitNativeRemoteCostKeyV1("same",row.args,row.primary)!==undefined).toBe(row.scoped);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("worker metadata teaches the actual remote deadline store",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"worker-metadata-"));
 try{
  const stamp=(ms:number)=>({seconds:Math.floor(ms/1000),nanos:(ms%1000)*1000000});
  const phases=remoteExecutionPhasesOfMetadataV1({worker_start_timestamp:stamp(0),input_fetch_start_timestamp:stamp(100),input_fetch_completed_timestamp:stamp(46322),execution_start_timestamp:stamp(46322),execution_completed_timestamp:stamp(52380),output_upload_start_timestamp:stamp(52384),output_upload_completed_timestamp:stamp(52561),worker_completed_timestamp:stamp(52661)});
  const key=unitNativeRemoteCostKeyV1("semio_plugin_describe",cases[0]!.args,true)!;
  recordRemoteFinalCostV1(root,key,phases,false);
  expect(phases).toEqual({workerMilliseconds:52661,fetchMilliseconds:46222,executeMilliseconds:6058,uploadMilliseconds:177});
  expect(offloadDeadlineMillisecondsV1(readRemoteFinalCostV1(root,key),true)).toBe(105322);
 }finally{rmSync(root,{recursive:true,force:true});}
});
