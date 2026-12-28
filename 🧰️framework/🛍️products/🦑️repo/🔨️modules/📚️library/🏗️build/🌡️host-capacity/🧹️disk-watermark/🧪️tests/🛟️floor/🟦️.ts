/** 🛟️ The disk watermark keeps its reclaim lease bounded. */
import {expect,test} from "bun:test";
import {DISK_WATERMARK_POLICY_V1,readDiskWatermarkPolicyV1} from "../../🟦️.ts";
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

