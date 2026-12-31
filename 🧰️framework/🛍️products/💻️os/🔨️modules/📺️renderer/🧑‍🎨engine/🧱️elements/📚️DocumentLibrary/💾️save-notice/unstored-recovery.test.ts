import {expect,test} from "bun:test";
import cases from "./unstored-recovery.json" with {type:"json"};
import {saveUnstoredPortableV1} from "./unstored-recovery.ts";

for(const row of cases.save)test(`portable outcome ${row.result}`,async()=>{
 const handle={},seen:unknown[]=[];
 expect(await saveUnstoredPortableV1({handle,instanceId:7},async(h,i)=>{seen.push(h,i);return row.result as "saved"|"failed"|"too-large";})).toBe(row.accepted);
 expect(seen).toEqual([handle,7]);
});
test("refuses unavailable owner or export capability",async()=>{
 await expect(saveUnstoredPortableV1(null,async()=>"saved")).rejects.toThrow();
 await expect(saveUnstoredPortableV1({handle:{},instanceId:7},undefined)).rejects.toThrow();
});
