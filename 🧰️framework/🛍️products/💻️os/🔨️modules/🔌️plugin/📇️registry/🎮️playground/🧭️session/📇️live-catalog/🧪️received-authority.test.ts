import {expect,test} from "bun:test";
import {readReceivedCutScopedPluginRosterV1} from "./👓️.ts";
test("received roster rejects a fabricated invocation and cut",async()=>{
 await expect(readReceivedCutScopedPluginRosterV1({} as never,"studio",{} as never,{} as never)).rejects.toThrow();
});
