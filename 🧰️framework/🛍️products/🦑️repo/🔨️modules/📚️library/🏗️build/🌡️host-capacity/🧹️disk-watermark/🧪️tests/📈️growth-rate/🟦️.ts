/** 🧷️ Contract of the growth-aware floor: an image that fills the host faster than the capped share assumes is counted by its observed rate within the horizon, never beyond what it may still claim, and never while the host is roomy.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {DISK_WATERMARK_POLICY_V1,diskFloorLookaheadBytesV1,diskImageGrowthRateV1,type DiskImageFactsV1} from "../../🟦️.ts";

const GIB=1024**3,image=(allocatedBytes:number):DiskImageFactsV1=>({id:"rust",capacityBytes:96*GIB,freeBytes:20*GIB,allocatedBytes});
const horizon=DISK_WATERMARK_POLICY_V1.floor.growthHorizonSeconds;

test("the growth rate is the extra host blocks per second between two samples and zero for the first, a shrink or a stopped clock",()=>{
 expect(diskImageGrowthRateV1(undefined,{atMs:1000,allocatedBytes:GIB})).toBe(0);
 expect(diskImageGrowthRateV1({atMs:0,allocatedBytes:GIB},{atMs:10000,allocatedBytes:11*GIB})).toBe(GIB);
 expect(diskImageGrowthRateV1({atMs:0,allocatedBytes:10*GIB},{atMs:10000,allocatedBytes:GIB})).toBe(0);
 expect(diskImageGrowthRateV1({atMs:5,allocatedBytes:0},{atMs:5,allocatedBytes:GIB})).toBe(0);
});

test("a fast writer is counted by its rate within the horizon, a slow one by the capped share",()=>{
 const rows=[image(40*GIB)],outstanding=56*GIB,tight=2*GIB;
 const share=diskFloorLookaheadBytesV1(tight,rows,DISK_WATERMARK_POLICY_V1,228*GIB);
 expect(share).toBeLessThan(outstanding);
 const fast=diskFloorLookaheadBytesV1(tight,rows,DISK_WATERMARK_POLICY_V1,228*GIB,outstanding/horizon);
 expect(fast).toBe(outstanding);
 expect(diskFloorLookaheadBytesV1(tight,rows,DISK_WATERMARK_POLICY_V1,228*GIB,1)).toBe(share);
});

test("the projection never exceeds what the images may still claim and a roomy host counts nothing",()=>{
 const rows=[image(90*GIB)];
 expect(diskFloorLookaheadBytesV1(2*GIB,rows,DISK_WATERMARK_POLICY_V1,228*GIB,1e12)).toBe(6*GIB);
 expect(diskFloorLookaheadBytesV1(200*GIB,rows,DISK_WATERMARK_POLICY_V1,228*GIB,1e12)).toBe(0);
});
