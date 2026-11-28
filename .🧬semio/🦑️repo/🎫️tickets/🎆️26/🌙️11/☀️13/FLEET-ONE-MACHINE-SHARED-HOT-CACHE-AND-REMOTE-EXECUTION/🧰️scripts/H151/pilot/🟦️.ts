import{test}from"bun:test";
import{runSliceV1}from"../drv/🟨️.ts";
test("slice pilot",async()=>{await runSliceV1({label:"pilot",owners:12,offset:1,width:4,seconds:600,snapshots:[12]});},1200000);
