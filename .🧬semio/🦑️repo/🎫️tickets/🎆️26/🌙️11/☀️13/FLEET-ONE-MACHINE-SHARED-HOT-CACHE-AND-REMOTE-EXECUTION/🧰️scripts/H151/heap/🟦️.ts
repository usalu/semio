import{test}from"bun:test";
import{runSliceV1}from"../drv/🟨️.ts";
test("slice with heap profile: 300 owners at width 4",async()=>{await runSliceV1({label:"heap",owners:300,offset:0,width:4,seconds:1500,snapshots:[100,300]});},1750000);
