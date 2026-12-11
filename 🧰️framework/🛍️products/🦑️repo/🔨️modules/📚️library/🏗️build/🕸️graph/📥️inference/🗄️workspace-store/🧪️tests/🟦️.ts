import{expect,test}from"bun:test";
import{workspaceAnalysisStoreDirectoryV1}from"../🟨️.mjs";

/** 🗄️ Contract: the workspace analysis store lies as `sa` beside the workspace closure store, and there is none without a closure store.
 * @see ../🟨️.mjs */
test("the workspace analysis store is sa beside the closure store",()=>{
 expect(workspaceAnalysisStoreDirectoryV1("/ws",()=>"/data/ws/ce")).toBe("/data/ws/sa");
 expect(workspaceAnalysisStoreDirectoryV1("/ws",()=>undefined)).toBeUndefined();
});
