import{expect,test}from"bun:test";
import{renderRepoErrorV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import{refusePartitionMoveV1}from"../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🚚️moves/🟦️.ts";
import{ensureProductsImageAttachedV1,type ProductsImagePortsV1}from"../🟦️.ts";
const root="/Users/test/semio",fake=(over:Readonly<{platform?:string;attach?:ProductsImagePortsV1["attach"];birth?:ProductsImagePortsV1["birth"];live?:boolean;image?:boolean;anchored?:boolean}>={}):{ports:ProductsImagePortsV1;calls:string[][];births:string[]}=>{const calls:string[][]=[];let live=over.live??false;const births:string[]=[];return{calls,births,ports:{platform:over.platform??"darwin",mounted:()=>live,anchored:()=>over.anchored??false,imageExists:()=>over.image??true,birth:over.birth??((_root,directory)=>{births.push(directory);}),attach:async(mount,image)=>{calls.push([mount,image]);if(over.attach)return over.attach(mount,image);live=true;return"ok";}}};};
test("a detached products image is attached through the shared primitive at its mount, from its fixed image, and an attached one is left alone",async()=>{
 const detached=fake();expect(await ensureProductsImageAttachedV1(root,detached.ports)).toBe("attached");
 expect(detached.calls).toEqual([[`${root}/.cache/b/p/m`,`${root}/.cache/b/p/fixed.dmg`]].map(row=>row));
 const live=fake({live:true});expect(await ensureProductsImageAttachedV1(root,live.ports)).toBe("mounted");expect(live.calls).toEqual([]);
 expect(await ensureProductsImageAttachedV1(root,fake({platform:"linux"}).ports)).toBe("native");
});
test("a failed attach, or an attach that leaves no mount, is a typed bilingual refusal that names the image",async()=>{
 const failing=fake({attach:async()=>{throw new Error("hdiutil: attach failed - Resource busy");}});
 const error=await ensureProductsImageAttachedV1(root,failing.ports).then(()=>undefined,failure=>failure);
 expect(error).toMatchObject({code:"failed",key:"build.remote-execution.the-products-image-could-not-be-attached"});
 expect(renderRepoErrorV1(error,"en")).toContain("could not be attached: hdiutil: attach failed");expect(renderRepoErrorV1(error,"de")).toContain("ließ sich nicht anhängen");
 const silent=fake({attach:async()=>"ok"});await expect(ensureProductsImageAttachedV1(root,silent.ports)).rejects.toMatchObject({code:"failed"});
});
test("an unborn partition without image or anchor is born in place, an anchored one is left alone and a failed birth is a typed refusal",async()=>{
 const unborn=fake({image:false});expect(await ensureProductsImageAttachedV1(root,unborn.ports)).toBe("born");expect(unborn.births).toEqual([`${root}/.cache/b/p`]);expect(unborn.calls).toEqual([]);
 const anchored=fake({image:false,anchored:true});expect(await ensureProductsImageAttachedV1(root,anchored.ports)).toBe("mounted");expect(anchored.births).toEqual([]);
 const failing=fake({image:false,birth:()=>{throw new Error("Empty original placeholder directory required");}});
 await expect(ensureProductsImageAttachedV1(root,failing.ports)).rejects.toMatchObject({code:"failed",key:"build.remote-execution.the-products-image-could-not-be-attached"});
 const refusal=refusePartitionMoveV1({key:"content-stays-written",values:{directory:`${root}/.cache/b/p`,path:"x",minutes:1,again:9}}),held=fake({image:false,birth:()=>{throw refusal;}});
 await expect(ensureProductsImageAttachedV1(root,held.ports)).rejects.toBe(refusal);
});
