/** 🧹️ Contract: a collection waits for the queued exclusive turn of an image far beyond the hold-and-wait grace while it holds its single-flight lease (the drain of a pressure retirement), but still may not wait for anything else it does not declare. */
import {expect,test} from "bun:test";
import authored from "../../🔣️policy.json";
import {checkHoldAndWaitV1,classifyLeaseResourceV1,readLeaseOrderPolicyV1} from "../../🟦️.ts";

const policy=readLeaseOrderPolicyV1(authored),held=[{directory:"/w/.cache/b/l",resource:"cache-gc-instance:/w",mode:"exclusive" as const,atMs:1,task:1}],request=(resource:string)=>({directory:"/w/.cache/b/l",resource,mode:"exclusive" as const,nonblocking:false});
test("the single-flight lease of a collection is its own class and the image drain it waits for is a declared edge",()=>{
 expect(classifyLeaseResourceV1(policy,"cache-gc-instance:/w").id).toBe("cache-gc-instance");
 expect(checkHoldAndWaitV1(policy,held,request("native-fixed-image:/w/.cache/b/r"),policy.holdAndWait.graceMilliseconds*100)).toBeUndefined();
});
test("a wait of a collection for a lease it did not declare is still refused after the grace",()=>{
 expect(checkHoldAndWaitV1(policy,held,request("rust:/w"),policy.holdAndWait.graceMilliseconds)?.kind).toBe("hold-and-wait");
});
