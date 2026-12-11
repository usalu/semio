/** 🗄️ Contract: owner discovery enables the source analysis store of the workspace before any project is read, so the counters of a service report it enabled.
 * @see ../../📦️project-nodes/🟨️.mjs */
import {afterAll,expect,test} from "bun:test";
import {resolve} from "node:path";
import {sourceAnalysisCountersV1,useSourceAnalysisStoreV1} from "../../../../👁️observation/🟨️.mjs";
import {useWorkspaceAnalysisStoreV1} from "../../🗄️workspace-store/🟨️.mjs";
const workspace=resolve(import.meta.dir,"../../../../../../../../../../../../..");
afterAll(()=>useSourceAnalysisStoreV1(undefined));
test("the workspace store is enabled from the closure store of the workspace and disabled by the environment switch",()=>{
 useSourceAnalysisStoreV1(undefined);
 expect(sourceAnalysisCountersV1().storeEnabled).toBe(false);
 useWorkspaceAnalysisStoreV1(workspace);
 expect(sourceAnalysisCountersV1().storeEnabled).toBe(true)
 useWorkspaceAnalysisStoreV1(workspace,{SEMIO_ANALYSIS_STORE:"off"});
 expect(sourceAnalysisCountersV1().storeEnabled).toBe(false);
});
