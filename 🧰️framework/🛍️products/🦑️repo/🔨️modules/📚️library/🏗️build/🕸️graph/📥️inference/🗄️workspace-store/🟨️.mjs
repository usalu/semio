import {analysisStoreDirectoryOfV1,useAnalysisStoreV1} from "../📦️project-nodes/🟨️.mjs";
import {closureStoreDirectoryV1} from "../🧭️script-inputs/🟨️.mjs";

/** 🗄️ The source analysis store of the workspace dataset: `sa` beside the workspace closure store, or none while the workspace has no data directory.
 * @see ../📦️project-nodes/🟨️.mjs `analysisStoreDirectoryOfV1` */
export const workspaceAnalysisStoreDirectoryV1=(workspaceRoot,closureStore=closureStoreDirectoryV1)=>analysisStoreDirectoryOfV1(closureStore(workspaceRoot));

/** 🗄️ Makes this process use the source analyses of the workspace dataset, so the graph load and the owner discovery deriver take a parse another process stored instead of parsing again (`SEMIO_ANALYSIS_STORE=off` switches it off), exactly as the project inference does for its own read.
 * @see ../../📥️load/🟦️.ts the load, ../🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs the deriver */
export function useWorkspaceAnalysisStoreV1(workspaceRoot,environment=process.env,closureStore=closureStoreDirectoryV1){useAnalysisStoreV1(workspaceRoot,workspaceAnalysisStoreDirectoryV1(workspaceRoot,closureStore),environment);}
