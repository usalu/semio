/** 🧷️ Contract of the compaction after eviction: an attached image whose host blocks exceed its use by the slack floor is due, so the collection that evicted inside it returns the host bytes.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {IMAGE_SLACK_V1,imageSlackDueV1,slackFloorV1,type ImageRowV1} from "../../🟦️.ts";

const GIB=1024**3,row=(over:Partial<ImageRowV1>):ImageRowV1=>({id:"rust",directory:"/c/b/r",mounted:true,allocatedBytes:61*GIB,usedBytes:5*GIB,slackBytes:55*GIB,...over});

test("a mounted image with slack above the floor is due, below the floor or detached or unknown it is not",()=>{
 const floor=slackFloorV1(row({}),IMAGE_SLACK_V1);
 expect(imageSlackDueV1([row({})],"rust")).toBe(true);
 expect(imageSlackDueV1([row({slackBytes:floor-1})],"rust")).toBe(false);
 expect(imageSlackDueV1([row({mounted:false})],"rust")).toBe(false);
 expect(imageSlackDueV1([row({})],"graph")).toBe(false);
});
