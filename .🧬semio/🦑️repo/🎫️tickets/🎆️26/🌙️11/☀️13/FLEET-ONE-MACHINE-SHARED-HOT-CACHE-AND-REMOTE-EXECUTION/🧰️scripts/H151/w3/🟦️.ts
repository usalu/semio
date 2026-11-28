import{test}from"bun:test";
import{runSliceV1}from"../drv/🟨️.ts";
test("slice rate: 300 owners at width 3",async()=>{await runSliceV1({label:"w3",owners:300,offset:1,width:3,seconds:1500,snapshots:[]});},1750000);
