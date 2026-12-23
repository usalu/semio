/** 🍽️ Contract: a requester names no worker that would refuse its job because it serves nothing until promoted. */
import {expect,test} from "bun:test";
import {checkoutPeerTakesV1} from "../🪪️eligibility/🟦️.ts";
import fixture from "../🪪️eligibility/🧪️serving.json" with {type:"json"};

test("a worker that does not serve takes recovery jobs only",()=>{
 for(const row of fixture.cases)expect(checkoutPeerTakesV1(row.serving,row.capability??undefined),row.name).toBe(row.takes);
});
