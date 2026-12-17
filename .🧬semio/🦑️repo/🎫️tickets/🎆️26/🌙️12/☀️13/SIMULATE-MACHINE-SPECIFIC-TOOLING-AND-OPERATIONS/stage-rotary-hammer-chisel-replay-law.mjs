import {makePhysicalReplayLaw} from "./make-physical-replay-law.mjs";
export const plannedEdits=await makePhysicalReplayLaw(globalThis.rotaryChiselReplayPrefix,{
    folder:"🪨️rotary-chisel",module:"rotary_chisel_replay",fixture:"rotary-hammer-chisel-channel.json",law:"rotary-hammer-chisel-replay-law.rs",
});
