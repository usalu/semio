import{P}from"../🧱️guards/🟨️.mjs";

/** 🌊 The owners one wave re-infers: the policy wave, or its share when the load was granted `basisPoints` of the memory it asked for (the host could not give more: `SEMIO_SLICE_WAVE_BASIS_POINTS`, set by the slice pool), never fewer than one. The wave is what bounds the memory of a build, so a narrower grant means smaller waves: slower, never a wait.
 * @see ../../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
export function scaledOwnerWaveV1(ownerWave,basisPoints){
 const share=Number(basisPoints);
 return Number.isFinite(share)&&share>0&&share<10000?Math.max(1,Math.floor(ownerWave*share/10000)):Math.max(1,ownerWave);
}

/** 📈️ The owners of the wave after one that took `elapsedMilliseconds` for `size` owners and inferred `inferred` of them, `variableMilliseconds` of that time in the projects themselves: everything else is the fixed time of a wave (prime, setup, tail, yield), paid once whatever the size, so the next wave is as many owners as the rest of the time budget holds at the measured time per owner. It grows at most by the growth factor after a wave that re-inferred a quarter at most and by the inferring factor after one that re-inferred more, shrinks in proportion to what the budget allows, never falls below the base wave (which a round of the farm always fits) and never exceeds the maximum; a wave that said nothing about its inference returns to the base. Both bounds follow the share the host could grant (`basisPoints`).
 * @see ../🧬️schema/🔣️.json */
export function nextOwnerWaveV1({size,elapsedMilliseconds,inferred,basisPoints,variableMilliseconds}){
 const base=scaledOwnerWaveV1(P.ownerWave,basisPoints);
 if(!Number.isSafeInteger(inferred)||inferred<0)return base;
 const maximum=Math.max(base,scaledOwnerWaveV1(P.ownerWaveMaximum,basisPoints)),elapsed=Math.max(1,elapsedMilliseconds);
 const variable=Number.isFinite(variableMilliseconds)?Math.min(elapsed,Math.max(1,variableMilliseconds)):elapsed,room=P.ownerWaveBudgetMilliseconds-(elapsed-variable);
 const fitting=room<=0?base:Math.floor(size*room/variable),growth=inferred*4<=size?P.ownerWaveGrowth:P.ownerWaveGrowthInferring;
 return Math.max(base,Math.min(maximum,size*growth,fitting));
}

/** 🧽️ The changed paths a later wave of one build still has to treat as changes: the test features and policy scripts the first wave discovered again are absorbed in its tagged owners, so a later wave keeps those owners instead of discovering the tests and policies of the whole graph again. */
export function absorbedWaveChangesV1(paths,waves){
 return waves>0?paths.filter(path=>!path.endsWith(".feature")&&!path.endsWith("📜️script.ts")):paths;
}
