/** 🪜️ Contract: crossing an image's soft watermark plans an in-image collection of at least the deficit to the soft watermark; a host reclaim that freed nothing, or a narrow in-image reclaim that freed nothing, falls through to a wider in-image collection instead of repeating itself.
 * @see ../../🟦️.ts `decideDiskImagesV1`, `diskImageReclaimV1`, `diskImageFirstV1` */
import {expect,test} from "bun:test";
import {DISK_WATERMARK_POLICY_V1,decideDiskImagesV1,diskImageFirstV1,diskImageReclaimV1,resolveDiskImageMarksV1,type DiskImageFactsV1} from "../../🟦️.ts";

const GIB=1024**3,rust=(freeBytes:number):DiskImageFactsV1=>({id:"rust",capacityBytes:30*GIB,freeBytes,allocatedBytes:28*GIB}),marks=resolveDiskImageMarksV1({capacityBytes:30*GIB});
const decide=(image:DiskImageFactsV1,last:Parameters<typeof decideDiskImagesV1>[0]["last"]={},nowMs=1e9)=>decideDiskImagesV1({images:[image],marks:()=>marks,levels:{},last,hostLevel:"ok",host:{freeBytes:10*GIB,softBytes:25*GIB},running:false,nowMs,mode:"enforce"});

test("below the soft watermark with collectable units the warden plans an in-image gc of at least the deficit to soft",()=>{
 const image=rust(marks.softBytes-GIB),want=decide(image).want!;
 expect(want).toMatchObject({scope:"image",image:"rust",level:"soft"});
 const plan=diskImageReclaimV1(image,marks);
 expect(plan.reclaimBytes).toBeGreaterThanOrEqual(marks.softBytes-image.freeBytes);
 expect(plan.reclaimBytes).toBe(marks.targetBytes-image.freeBytes);
 expect(plan.arguments).toEqual(["cache","gc",`--reclaim=${plan.reclaimBytes}`,"--area=unit-cache,cargo-store"]);
});

test("a hard image is reclaimed inside the image for at least the deficit to its target",()=>{
 const image=rust(137*1024**2),plan=diskImageReclaimV1(image,marks);
 expect(decide(image).want).toMatchObject({scope:"image",level:"hard"});
 expect(plan.reclaimBytes).toBeGreaterThanOrEqual(marks.softBytes-image.freeBytes);
});

test("a futile narrow in-image reclaim escalates at once to the wide areas of the partition, bypassing the cooldown",()=>{
 const image=rust(marks.hardBytes-1),last={"image:rust":{endedMs:1e9-1,freedBytes:0,outcome:"futile" as const}};
 expect(decide(image,last).want).toMatchObject({scope:"image",widen:true});
 const plan=diskImageReclaimV1(image,marks,DISK_WATERMARK_POLICY_V1,true);
 expect(plan.arguments.at(-1)!.split("=")[1]!.split(",")).toEqual([...DISK_WATERMARK_POLICY_V1.images.widenAreas.rust!]);
});

test("a futile wide in-image reclaim cools down like any other",()=>{
 const image=rust(marks.hardBytes-1),last={"image:rust":{endedMs:1e9-1,freedBytes:0,outcome:"futile" as const,widened:true}};
 expect(decide(image,last).want).toBeUndefined();
});

test("a host reclaim that freed zero host bytes falls through to the in-image gc; a hard image outranks a soft host",()=>{
 const want={scope:"image" as const,level:"soft" as const};
 expect(diskImageFirstV1({hostStart:"hard",hostLast:"futile",want})).toBe(true);
 expect(diskImageFirstV1({hostStart:"soft",hostLast:"reclaimed",want:{scope:"image",level:"hard"}})).toBe(true);
 expect(diskImageFirstV1({hostStart:"hard",hostLast:"reclaimed",want})).toBe(false);
 expect(diskImageFirstV1({hostStart:"hard",hostLast:"futile",want:{scope:"compact",level:"hard"}})).toBe(false);
 expect(diskImageFirstV1({hostLast:"futile",want})).toBe(false);
});

test("a partition whose wide areas equal its narrow ones does not escalate and cools down",()=>{
 const image={id:"products",capacityBytes:12*GIB,freeBytes:GIB,allocatedBytes:11*GIB},productMarks=resolveDiskImageMarksV1({capacityBytes:12*GIB}),last={"image:products":{endedMs:1e9-1,freedBytes:0,outcome:"futile" as const}};
 expect(decideDiskImagesV1({images:[image],marks:()=>productMarks,levels:{},last,hostLevel:"ok",host:{freeBytes:10*GIB,softBytes:25*GIB},running:false,nowMs:1e9,mode:"enforce"}).want).toBeUndefined();
});
