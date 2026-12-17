import {makePhysicalReplayLaw} from "./make-physical-replay-law.mjs";
export const plannedEdits=await makePhysicalReplayLaw(globalThis.millingFaceReplayPrefix,{
    folder:"🛠️face-mill",module:"milling_face_replay",fixture:"milling-machine-face-mill.json",law:"milling-machine-face-mill-replay-law.rs",
});
