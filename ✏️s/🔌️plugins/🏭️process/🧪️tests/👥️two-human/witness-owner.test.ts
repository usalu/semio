import {expect,test} from "bun:test";

test("first-party Process witnesses expose the complete journey owners",async()=>{
 const edit=await import("./process-two-peer-edit.ts"),cross=await import("./process-two-peer-cross-undo.ts"),journeys=await import("./process-two-peer-journeys.ts"),law=await import("./process-two-peer-law.ts");
 expect(typeof edit.createEditWitness).toBe("function");expect(typeof cross.createEditWitness).toBe("function");expect(typeof journeys.createReconnectWitness).toBe("function");expect(typeof journeys.createEditWitness).toBe("function");expect(typeof law.splitBaselineV1).toBe("function");
});
