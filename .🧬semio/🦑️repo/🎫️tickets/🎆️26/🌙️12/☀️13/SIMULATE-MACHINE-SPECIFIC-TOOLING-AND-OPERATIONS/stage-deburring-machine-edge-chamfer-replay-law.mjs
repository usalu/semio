import {makePhysicalReplayLaw} from "./make-physical-replay-law.mjs";
export const plannedEdits=await makePhysicalReplayLaw(globalThis.deburringEdgeReplayPrefix,{
    folder:"🔷️edge-chamfer",module:"edge_chamfer_replay",fixture:"deburring-machine-edge-chamfer.json",law:"deburring-machine-edge-chamfer-replay-law.rs",
});
