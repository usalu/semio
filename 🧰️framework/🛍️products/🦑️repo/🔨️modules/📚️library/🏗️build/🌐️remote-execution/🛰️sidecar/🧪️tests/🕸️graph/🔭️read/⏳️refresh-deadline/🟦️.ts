/** ⏳️ Contract: a background refresh of the graph ends by stall; its hard maximum `refreshMaximumMilliseconds` of the schema policy is far above the `inferMaximumMilliseconds` of a request; the watch of the server and the hard maximum of the runner follow the same figure.
 * @see ../../../../🕸️graph/🔭️read/🟦️.ts */
import{expect,test}from"bun:test";
import{createGraphReadWatchV1,wantedServerPolicyV1}from"../../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{graphReadPolicyV1}from"../../../../🕸️graph/🔭️read/🟦️.ts";

test("the refresh deadline is declared and longer than the maximum of a request",()=>{
 expect(wantedServerPolicyV1.refreshMaximumMilliseconds).toBeGreaterThan(0);expect(wantedServerPolicyV1.refreshMaximumMilliseconds).toBeGreaterThan(wantedServerPolicyV1.inferMaximumMilliseconds);
 expect(graphReadPolicyV1(wantedServerPolicyV1,"refresh").inferMaximumMilliseconds).toBe(wantedServerPolicyV1.refreshMaximumMilliseconds);
 expect(graphReadPolicyV1(wantedServerPolicyV1,"request").inferMaximumMilliseconds).toBe(wantedServerPolicyV1.inferMaximumMilliseconds);
});

test("a refresh is judged too long only after its own deadline, long after a request",()=>{
 let time=0;
 const refresh=createGraphReadWatchV1(graphReadPolicyV1(wantedServerPolicyV1,"refresh"),()=>time),request=createGraphReadWatchV1(graphReadPolicyV1(wantedServerPolicyV1,"request"),()=>time);
 time=wantedServerPolicyV1.refreshMaximumMilliseconds-1;expect(refresh.verdict()).not.toBe("too-long");
 time=wantedServerPolicyV1.refreshMaximumMilliseconds;expect(refresh.verdict()).toBe("too-long");expect(request.verdict()).toBe("too-long");
});
