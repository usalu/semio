import {expect,test} from "bun:test";
import {withIssuedNativeSourceV1} from "../🟦️.ts";

test("issuer retains the selected held identity until its action returns",async()=>{
 const source={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:1},input={root:"/held",cwd:"/held",file:"a.rs",receipt:{} as never,manifest:7,platform:"linux" as const,arch:"x64" as const};let calls=0;
 const result=await withIssuedNativeSourceV1(input,async request=>{expect(request.source).toEqual(source);return "done";},{measure:()=>{calls++;return source;}});expect(result).toBe("done");expect(calls).toBe(2);
 calls=0;await expect(withIssuedNativeSourceV1(input,async()=>"done",{measure:()=>({...source,digest:(++calls===1?"a":"b").repeat(64)})})).rejects.toThrow();
});
