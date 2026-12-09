/** 🎯️ Contract: the reclaim of a pressed cache image names areas of its partition that the cache ledger declares; a partition id is no area id (`--area=dependencies` once selected nothing, so 198 reclaims in a row freed 0 B).
 * @see ../../🔣️.json `images.areas`
 * @see ../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {DISK_WATERMARK_POLICY_V1,diskImageReclaimV1,type DiskImageFactsV1} from "../../🟦️.ts";
import ledger from "../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json";

const declared=new Map((ledger.areas as readonly {id:string;partition?:string}[]).map(area=>[area.id,area.partition]));

test("every image partition has reclaim areas and each is a ledger area of that very partition",()=>{
 const policy=DISK_WATERMARK_POLICY_V1.images;
 for(const partition of policy.partitions){
  const areas=policy.areas[partition];
  expect(areas?.length??0,partition).toBeGreaterThan(0);
  for(const area of areas!)expect(declared.get(area),`${partition}:${area}`).toBe(partition);
 }
});

test("the reclaim arguments of a full dependencies image name its ledger area, never the partition id",()=>{
 const image={id:"dependencies",capacityBytes:29<<30,freeBytes:1<<30,allocatedBytes:28<<30} as DiskImageFactsV1;
 const plan=diskImageReclaimV1(image,{softBytes:4<<30,hardBytes:2<<30,targetBytes:6<<30} as never);
 expect(plan.arguments.at(-1)).toBe("--area=remote-execution-worker");
 expect(readFileSync(new URL("../../🔣️.json",import.meta.url),"utf8")).toContain("remote-execution-worker");
});
