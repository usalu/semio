import {test,expect} from "bun:test";
import fixture from "./received-cut.json" with {type:"json"};
import {readReceivedCutScopedPluginRosterV1} from "../👓️.ts";

test("received-cut roster refuses a forged source authority",async()=>{
 expect(fixture.expected).toBe("refuse");
 await expect(readReceivedCutScopedPluginRosterV1({capabilities:{}} as never,fixture.variant,{sourceDigest:fixture.sourceDigest} as never,{} as never)).rejects.toThrow();
});
