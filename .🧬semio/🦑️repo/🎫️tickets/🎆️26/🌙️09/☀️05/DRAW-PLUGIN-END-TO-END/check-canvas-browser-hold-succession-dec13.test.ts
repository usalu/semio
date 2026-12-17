import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {OriginalBrowserFrameSource,type OriginalBrowserFrameNative} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🎟️original/🟦️.ts";
import {KernelOriginalBootstrapStock,RootOriginalBootstrapOwner} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";

test("blocked succession permits a frame turn and successful succession keeps its original operation",async()=>{
 const grant={maximumItems:100,maximumCopyBytes:1000,maximumCapacityBytes:1000,maximumReleaseBytes:1000,maximumDepth:8};
 const resources={grant,fuel:100,maximumElapsedUs:10000n};
 const pool=new KernelOriginalBootstrapStock({version:1,operation:resources,stock:{...resources,grant:{...grant,maximumItems:200,maximumCopyBytes:2000,maximumCapacityBytes:2000,maximumReleaseBytes:2000},fuel:200}});
 const admission=pool.admit();let raw:bigint[]=[],refusal=0,attempt=0,continuations=0,hold=true;let wake!:()=>void;
 const record=(args:readonly unknown[],bytes=0,items=0,work=0)=>{raw=[args[0] as bigint,args[1] as bigint,args[2] as bigint,args[0] as bigint,args[9] as bigint,args[8] as bigint,...args.slice(3,8).map(x=>BigInt(x as number)),BigInt(items),BigInt(bytes),0n,0n,BigInt(work)]};
 const native:OriginalBrowserFrameNative={
  admitOriginalFrame(...a){record(a);return true},originalFrameReceiptScalar(i){return raw[i]!},originalFrameReceiptRefusal(){return refusal},
  assetDecodeStep(...a){record(a,800);return 1},
  succeedOriginalFrame(...a){expect(a[0]).toBe(admission.operation);expect(hold).toBe(true);attempt++;if(attempt===1){refusal=1;record(a);return 2}refusal=0;record(a,80,1,1);return 1},
  tick(_t,_s,_p,...a){expect(a[0]).toBe(admission.operation);refusal=0;continuations++;record(a);return 0},
  originalFrameOutputLength(){return 0},originalFrameOutputByte(){return 0},acknowledgeOriginalFrameOutput(){return true},
  closeOriginalFrame(...a){record(a);hold=false;return true},closeOriginalFrameContext(...a){record(a);return true},
 };
 const source=new OriginalBrowserFrameSource(native,new RootOriginalBootstrapOwner(pool),admission,()=>100n,new WebAssembly.Memory({initial:1}));await source.admit();source.assetDecode();
 let resumed=new Promise<void>(r=>{wake=r});source.setReceiptWake(()=>wake());expect(source.receiptReady("frame")).toBe(false);await resumed;
 expect(source.receiptReady("frame")).toBe(true);expect(source.tick(1,1n,1n)).toBeUndefined();expect(continuations).toBe(1);expect(hold).toBe(true);
 resumed=new Promise<void>(r=>{wake=r});expect(source.receiptReady("frame")).toBe(false);await resumed;expect(source.receiptReady("frame")).toBe(true);
 expect(source.source.operation).toBe(admission.operation);expect(source.source.tenure).not.toBe(admission.operation);expect(source.tick(2,2n,2n)).toBeUndefined();expect(continuations).toBe(2);expect(hold).toBe(true);
 const db=new Database(":memory:");try{expect(db.query("SELECT ? - ? AS remaining").get(1000,800)).toEqual({remaining:200})}finally{db.close()}await source.close();expect(hold).toBe(false);
});
