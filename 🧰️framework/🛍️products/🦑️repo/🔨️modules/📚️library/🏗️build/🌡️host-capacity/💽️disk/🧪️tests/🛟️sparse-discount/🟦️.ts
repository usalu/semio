/** 🧷️ Contract of the command admission against sparse images: the host free bytes a command is judged by lose the growth the images may still claim, by share and by observed rate, and an unreadable image table never blocks.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {discountSparseGrowthV1} from "../../🟦️.ts";

const GIB=1024**3,facts=(freeBytes:number)=>({partition:"/",totalBytes:228*GIB,freeBytes}) as never;
const rows=(allocatedBytes:number)=>()=>[{id:"rust",capacityBytes:96*GIB,freeBytes:20*GIB,allocatedBytes}];

test("a roomy host is judged by its plain free bytes",()=>{
 expect(discountSparseGrowthV1(facts(100*GIB),"/r1","/w",()=>0,rows(40*GIB))).toEqual(facts(100*GIB));
});

test("a tight host loses the capped share of the unwritten image capacity, and the observed rate raises it up to the whole claim",()=>{
 let now=0;const clock=()=>now;
 const first=discountSparseGrowthV1(facts(10*GIB),"/r2","/w",clock,rows(40*GIB));
 expect(first?.freeBytes).toBeLessThan(10*GIB);
 now=1000;
 const fast=discountSparseGrowthV1(facts(10*GIB),"/r2","/w",clock,rows(80*GIB));
 expect(fast?.freeBytes).toBe(0);
});

test("an image table that cannot be read never blocks a command",()=>{
 expect(discountSparseGrowthV1(facts(5*GIB),"/r3","/w",()=>0,()=>{throw new Error("no table");})).toEqual(facts(5*GIB));
 expect(discountSparseGrowthV1(undefined,"/r4","/w")).toBeUndefined();
});
