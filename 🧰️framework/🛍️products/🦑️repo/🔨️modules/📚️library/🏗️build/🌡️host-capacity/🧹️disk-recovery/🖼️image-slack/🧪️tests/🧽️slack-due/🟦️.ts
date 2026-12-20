/** 📏️ Contract of the remaining image slack threshold.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {IMAGE_SLACK_V1,slackFloorV1,type ImageRowV1} from "../../🟦️.ts";

test("the floor is the greater of the schema minimum and allocation percentage",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT max(?1, ceil(?2 * ?3 / 100.0)) AS floor");
 for(const allocatedBytes of [0,1024**3,61*1024**3]){
  const row:ImageRowV1={id:"rust",directory:"/c/b/r",mounted:true,allocatedBytes,usedBytes:0,slackBytes:allocatedBytes};
  const expected=oracle.get(IMAGE_SLACK_V1.minimumSlackBytes,allocatedBytes,IMAGE_SLACK_V1.minimumSlackPercent) as {floor:number};
  expect(slackFloorV1(row),String(allocatedBytes)).toBe(expected.floor);
 }
});
