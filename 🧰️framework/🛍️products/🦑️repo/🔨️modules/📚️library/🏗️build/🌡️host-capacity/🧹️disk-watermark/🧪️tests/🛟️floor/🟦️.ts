/** 🛟️ The disk watermark keeps its reclaim lease bounded. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import overlayCases from "./🧫️fixtures/overlay.json" with {type:"json"};
import {DISK_WATERMARK_POLICY_V1,readDiskWatermarkPolicyV1,diskFloorSparseImagesV1} from "../../🟦️.ts";
import policyDocument from "../../🔣️.json";

test("every level declares the longest a reclaim may hold the exclusive gc lease and the hard level is the shorter",()=>{
 const {soft,hard}=DISK_WATERMARK_POLICY_V1.levels;
 expect(hard.runMaximumMilliseconds).toBeLessThan(soft.runMaximumMilliseconds);
 expect(soft.runMaximumMilliseconds).toBeLessThanOrEqual(3600000);
 expect(soft.areas).toContain("source-snapshots");
 const {runMaximumMilliseconds:_,...bare}=policyDocument.levels.hard;
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,levels:{...policyDocument.levels,hard:bare}})).toThrow();
 const evolved=readDiskWatermarkPolicyV1({...policyDocument,runMaximumMilliseconds:3600000});
 expect(evolved.levels).toEqual(DISK_WATERMARK_POLICY_V1.levels);
 expect(evolved).not.toHaveProperty("runMaximumMilliseconds");
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,levels:{...policyDocument.levels,hard:{...policyDocument.levels.hard,runMaximumMilliseconds:59999}}})).toThrow();
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,levels:{...policyDocument.levels,hard:{...policyDocument.levels.hard,runMaximumMilliseconds:3600001}}})).toThrow();
});


test("overlay selection names only the active authored backing",()=>{
 const floor={...DISK_WATERMARK_POLICY_V1.floor,sparseImages:[{id:"overlay" as const},{id:"cas",backing:"{home}/.cache/semio/cas.sparsebundle",mount:"{home}/.cache/semio/cas"}]};
 using db=new Database(":memory:");
 for(const row of overlayCases){
  const paths=diskFloorSparseImagesV1(floor,row.home),backing=row.backing as Record<string,{size:number;blocks:number}>,free=row.free as Record<string,number>;
  const actual=paths.filter(path=>backing[path.backing]!==undefined&&free[path.mount]!==undefined).map(path=>({id:path.id,capacityBytes:backing[path.backing]!.size,freeBytes:free[path.mount]!,allocatedBytes:backing[path.backing]!.blocks*512}));
  expect(actual).toEqual(row.expected);
  for(const image of actual){const oracle=db.query("select ? * 512 as allocated").get(backing[paths.find(path=>path.id===image.id)!.backing]!.blocks) as {allocated:number};expect(image.allocatedBytes).toBe(oracle.allocated);}
 }
});
