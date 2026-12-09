import{expect,test}from"bun:test";
import{renderRepoErrorV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import{ensureProductsImageAttachedV1,type ProductsImagePortsV1}from"../🟦️.ts";
const root="/Users/test/semio",fake=(over:Partial<ProductsImagePortsV1>&{live?:boolean}={}):{ports:ProductsImagePortsV1;calls:string[][]}=>{const calls:string[][]=[];let live=over.live??false;return{calls,ports:{platform:over.platform??"darwin",mounted:()=>live,attach:async(mount,image)=>{calls.push([mount,image]);if(over.attach)return over.attach(mount,image);live=true;return"ok";}}};};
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
