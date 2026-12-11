/** 🗄️ Contract: a selected read enables the source analysis store of the workspace on the discovery path itself, before the first owner is discovered (it was once enabled only on the authority-read path a selected read does not take, so the store stayed off live); the order is checked on the source, as the other read-order contracts of the load are.
 * @see ../../📥️load/🟦️.ts
 * @see ../../📥️inference/🗄️workspace-store/🟨️.mjs */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const source=readFileSync(resolve(import.meta.dir,"..","..","📥️load","🟦️.ts"),"utf8");
test("the store is enabled between the start of the discovery and the capture of its observations, for a selected read only",()=>{
 const started=source.indexOf("const discoveryStarted=performance.now();"),enabled=source.indexOf('if(selected)(await import("../📥️inference/🗄️workspace-store/🟨️.mjs")).useWorkspaceAnalysisStoreV1(root);'),captured=source.indexOf("const captured=remembered!==undefined");
 expect(started).toBeGreaterThan(0);
 expect(enabled).toBeGreaterThan(started);
 expect(captured).toBeGreaterThan(enabled);
});
test("the helper enables the store for the workspace and the environment switch turns it off",async()=>{
 const {sourceAnalysisCountersV1,useSourceAnalysisStoreV1}=await import("../../../👁️observation/🟨️.mjs"),{useWorkspaceAnalysisStoreV1}=await import("../../📥️inference/🗄️workspace-store/🟨️.mjs");
 const root=resolve(import.meta.dir,"../../../../../../../../../..");
 useSourceAnalysisStoreV1(undefined);useWorkspaceAnalysisStoreV1(root);
 try{expect(sourceAnalysisCountersV1().storeEnabled).toBe(true);useWorkspaceAnalysisStoreV1(root,{SEMIO_ANALYSIS_STORE:"off"});expect(sourceAnalysisCountersV1().storeEnabled).toBe(false);}finally{useSourceAnalysisStoreV1(undefined);}
});
