import {expect,test} from "bun:test";
import {createFleetGateV1} from "../🟦️.ts";

/** 🛂️ Contract: a signed request refused because the table of seen nonces is full is answered 503 with a retry-after, so a client treats it as a busy server it asks again and never as a refusal of its credentials or a dead cache (it was answered 503 `Busy` with no retry-after: 1 101 of 107 000 signed requests in 40 s, and the unit-cache wrapper read the cache as down).
 * @see ../🟦️.ts */
test("a busy verdict is answered 503 with a retry-after of one second and names the time of the server",async()=>{
 const gate=createFleetGateV1({tokens:{read:"r",write:"w"}}),answer=gate.respond({ok:false,status:503,serverTime:42});
 expect(answer.status).toBe(503);
 expect(answer.headers.get("retry-after")).toBe("1");
 expect(answer.headers.get("x-semio-time")).toBe("42");
 expect(await answer.text()).toBe("Busy\n");
 const unauthorized=gate.respond({ok:false,status:401,serverTime:42});
 expect(unauthorized.headers.get("retry-after")).toBeNull();
});
