import {expect,test} from "bun:test";
import {captureFrozenRepoReleaseSourceV1} from "../checkout.ts";

test("the frozen release cut is captured churn-tolerant, so peer edits never restart the capture",async()=>{
 const requests:Array<Record<string,unknown>>=[];
 const cut={version:1,digest:"d",files:1,reused:false,attempts:1};
 const capture=(async(request:Record<string,unknown>)=>{requests.push(request);return cut;}) as never;
 const control={signal:new AbortController().signal,checkAborted:()=>{}} as never;
 await captureFrozenRepoReleaseSourceV1("/w","/w/Cargo.toml",{} as never,control,undefined,capture);
 expect(requests).toHaveLength(1);
 expect(requests[0]!.churn).toBe("tolerant");
});

test("local source capture carries a fresh-only compiler guard",async()=>{const capture=(async(request:{beforeFreshCapture?:()=>Promise<void>})=>{expect(typeof request.beforeFreshCapture).toBe("function");return {version:1,digest:"d",files:1,reused:false,attempts:1};}) as never;const control={signal:new AbortController().signal,checkAborted:()=>{}} as never;await captureFrozenRepoReleaseSourceV1("/w","/w/Cargo.toml",{} as never,control,undefined,capture);});
