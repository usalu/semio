/** 🛟️ Contract: the disk floor of a worker. The share of the host blocks the cache images may still claim counts as spent once the host runs tight, a compaction of idle image blocks runs before any cache entry is evicted, and small amounts of reclaimable blocks (the in-place kick takes them back at a tight host) no longer wait for 8 GiB.
 * @see ../../🔣️.json
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createDiskWatermarkV1,type DiskWatermarkRunRequestV1} from "../../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,decideDiskImagesV1,diskFloorLookaheadBytesV1,diskVolumeScaledBytesV1,readDiskWatermarkPolicyV1,resolveDiskImageMarksV1,type DiskImageFactsV1} from "../../🟦️.ts";
import policyDocument from "../../🔣️.json";
import {measureSparseImageFactsV1} from "../../🔌️real/🟦️.ts";
import cases from "./🧫️fixtures/🔣️.json";

const GIB=1024**3,python=requirePinnedTestToolV1("python"),ENFORCING={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
const idle=()=>new Promise<void>(done=>{setImmediate(done);});

test("Law: the lookahead of the floor equals an independent Python implementation on every case",()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"./🐍️oracle/🐍️.py")],{input:JSON.stringify({policy:DISK_WATERMARK_POLICY_V1.floor,cases}),encoding:"utf8"});
 expect(run.status).toBe(0);
 const expected=JSON.parse(run.stdout) as number[];
 cases.forEach((row,index)=>{
  const ours=diskFloorLookaheadBytesV1(row.freeBytes,row.images as DiskImageFactsV1[],DISK_WATERMARK_POLICY_V1,row.totalBytes);
  expect(ours,row.name).toBe(expected[index]!);
  expect(ours,row.name).toBe(row.expected);
 });
});

test("the floor is a schema-declared part of the policy and a malformed floor is refused",()=>{
 expect(DISK_WATERMARK_POLICY_V1.floor).toEqual(policyDocument.floor);
 expect(DISK_WATERMARK_POLICY_V1.floor.lookaheadMaximum.maximumBytes).toBeLessThan(DISK_WATERMARK_POLICY_V1.platforms.darwin.soft.bytes);
 const {floor:_,...without}=policyDocument;
 expect(()=>readDiskWatermarkPolicyV1(without)).toThrow();
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,floor:{...policyDocument.floor,lookaheadSharePercent:0}})).toThrow();
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,floor:{...policyDocument.floor,extra:1}})).toThrow();
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,floor:{...policyDocument.floor,sparseImages:[{id:"overlay",backing:"x"}]}})).toThrow();
});

test("the floor and the lookahead cap scale with the volume, clamped to 16..96 GiB and 4..24 GiB",()=>{
 const {engageBelow,lookaheadMaximum}=DISK_WATERMARK_POLICY_V1.floor,GB=1e9;
 expect(engageBelow.minimumBytes).toBe(16*GIB);expect(engageBelow.maximumBytes).toBe(96*GIB);
 expect(diskVolumeScaledBytesV1(engageBelow,256*GB)).toBe(25.6*GB);
 expect(diskVolumeScaledBytesV1(engageBelow,512*GB)).toBe(51.2*GB);
 expect(diskVolumeScaledBytesV1(engageBelow,1000*GB)).toBe(100*GB);
 expect(diskVolumeScaledBytesV1(engageBelow,2000*GB)).toBe(96*GIB);
 expect(diskVolumeScaledBytesV1(engageBelow,50*GB)).toBe(16*GIB);
 expect(diskVolumeScaledBytesV1(engageBelow,undefined)).toBe(96*GIB);
 expect(diskVolumeScaledBytesV1(lookaheadMaximum,256*GB)).toBe(12.8*GB);
 expect(diskVolumeScaledBytesV1(lookaheadMaximum,1000*GB)).toBe(24*GIB);
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,floor:{...policyDocument.floor,engageBelow:{basisPoints:0,minimumBytes:1,maximumBytes:2}}})).toThrow();
});

test("every level declares the longest a reclaim may hold the exclusive gc lease and the hard level is the shorter",()=>{
 const {soft,hard}=DISK_WATERMARK_POLICY_V1.levels;
 expect(hard.runMaximumMilliseconds).toBeLessThan(soft.runMaximumMilliseconds);
 expect(soft.runMaximumMilliseconds).toBeLessThanOrEqual(3600000);
 expect(soft.areas).toContain("source-snapshots");
 const {runMaximumMilliseconds:_,...bare}=policyDocument.levels.hard;
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,levels:{...policyDocument.levels,hard:bare}})).toThrow();
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,runMaximumMilliseconds:3600000})).toThrow();
});

test("a compaction is a declared reclaim action with its own bound shorter than the soft level's",()=>{
 const {images,levels}=DISK_WATERMARK_POLICY_V1;
 expect(images.compactRunMaximumMilliseconds).toBeLessThan(levels.soft.runMaximumMilliseconds);
 const {compactRunMaximumMilliseconds:_,...bare}=policyDocument.images;
 expect(()=>readDiskWatermarkPolicyV1({...policyDocument,images:bare})).toThrow();
});

test("the sparse overlay and object-store images count with logical size, held blocks and the volume's free bytes; an unmounted one is left out",()=>{
 const rows=measureSparseImageFactsV1(DISK_WATERMARK_POLICY_V1,"/h",{backing:path=>path==="/h/.lv.asif"?{size:128*GIB,blocks:55*GIB/512}:undefined,freeBytes:()=>8*GIB});
 expect(rows).toEqual([{id:"overlay",capacityBytes:128*GIB,freeBytes:8*GIB,allocatedBytes:55*GIB}]);
 expect(measureSparseImageFactsV1(DISK_WATERMARK_POLICY_V1,"/h",{backing:()=>({size:GIB,blocks:1}),freeBytes:()=>undefined})).toEqual([]);
 expect(diskFloorLookaheadBytesV1(10*GIB,rows)).toBe(Math.min(DISK_WATERMARK_POLICY_V1.floor.lookaheadMaximum.maximumBytes,Math.floor(73*GIB*DISK_WATERMARK_POLICY_V1.floor.lookaheadSharePercent/100)));
});

test("an image whose host blocks exceed its use by 1 GiB is compacted at a tight host, 512 MiB is left alone",()=>{
 const marks=(image:DiskImageFactsV1)=>resolveDiskImageMarksV1({capacityBytes:image.capacityBytes});
 const decide=(allocatedBytes:number)=>decideDiskImagesV1({images:[{id:"rust",capacityBytes:32*GIB,freeBytes:20*GIB,allocatedBytes}],marks,levels:{},last:{},hostLevel:"hard",host:{freeBytes:5*GIB,softBytes:25*GIB},running:false,nowMs:0,mode:"enforce"}).want;
 expect(decide(13*GIB+GIB/2)?.scope).toBe("compact");
 expect(decide(12*GIB+GIB/2)).toBeUndefined();
});

const rig=(freeBytes:number,floor:typeof DISK_WATERMARK_POLICY_V1.floor,images:readonly DiskImageFactsV1[])=>{
 const scopes:string[]=[],arguments_:string[][]=[],states:ReturnType<ReturnType<typeof createDiskWatermarkV1>["state"]>[]=[];
 const controller=createDiskWatermarkV1({policy:{...ENFORCING,floor},platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:228*GIB,freeBytes}),images:()=>images.map(image=>({...image})),now:()=>0,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>undefined,publish:state=>{states.push(state);},run:async(request:DiskWatermarkRunRequestV1)=>{scopes.push(request.scope);arguments_.push([...request.arguments]);return{exitCode:0};}});
 return{controller,scopes,arguments_,states};
};

test("a host that is only tight because of the images' outstanding blocks is reclaimed before it is full, and a healthy one is left alone",async()=>{
 const images=[{id:"rust",capacityBytes:96*GIB,freeBytes:90*GIB,allocatedBytes:6*GIB}];
 const tight=rig(30*GIB,{...DISK_WATERMARK_POLICY_V1.floor,engageBelow:{basisPoints:10000,minimumBytes:40*GIB,maximumBytes:40*GIB}},images);
 tight.controller.tick("enforce");await idle();
 expect(tight.scopes).toEqual(["host"]);
 expect(tight.states.at(-1)?.floor?.lookaheadBytes).toBe(Math.min(diskVolumeScaledBytesV1(DISK_WATERMARK_POLICY_V1.floor.lookaheadMaximum,228*GIB),Math.floor(90*GIB*DISK_WATERMARK_POLICY_V1.floor.lookaheadSharePercent/100)));
 expect(tight.states.at(-1)?.volume?.freeBytes).toBe(30*GIB);
 const calm=rig(30*GIB,{...DISK_WATERMARK_POLICY_V1.floor,engageBelow:{basisPoints:10000,minimumBytes:20*GIB,maximumBytes:20*GIB}},images);
 calm.controller.tick("enforce");await idle();
 expect(calm.scopes).toEqual([]);
 expect(calm.states.at(-1)?.floor).toBeUndefined();
});

test("compaction runs before eviction at a tight host and an evicting reclaim only follows when it did not help",async()=>{
 const images=[{id:"rust",capacityBytes:32*GIB,freeBytes:20*GIB,allocatedBytes:20*GIB}];
 const first=rig(5*GIB,DISK_WATERMARK_POLICY_V1.floor,images);
 first.controller.tick("enforce");await idle();
 expect(first.scopes[0]).toBe("compact");
 const evicting=rig(5*GIB,{...DISK_WATERMARK_POLICY_V1.floor,compactBeforeEvict:false},images);
 evicting.controller.tick("enforce");await idle();
 expect(evicting.scopes[0]).toBe("host");
});

test("the reclaims of the floor are lease-aware commands: eviction is `repo cache gc`, which skips lanes of a running lease",async()=>{
 const images=[{id:"rust",capacityBytes:32*GIB,freeBytes:20*GIB,allocatedBytes:20*GIB}];
 const run=rig(5*GIB,DISK_WATERMARK_POLICY_V1.floor,images);
 for(let tick=0;tick<4;tick++){run.controller.tick("enforce");await idle();await idle();}
 for(const args of run.arguments_)expect(args.slice(0,2)).toEqual(["cache","gc"]);
 expect(run.arguments_.some(args=>args.some(arg=>arg.startsWith("--reclaim=")))).toBe(true);
});
