import{test}from"bun:test";
import{runSliceV1}from"../drv/🟨️.ts";
test("slice rate: 300 owners at width 8",async()=>{await runSliceV1({label:"w8",owners:300,offset:2,width:8,seconds:1500,snapshots:[]});},1750000);
