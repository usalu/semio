import type {BuildOwnerInputEffectsV1} from "../../🚪️admission/🟦️.ts";

/** 🧩️ One half of the question an owner is asked: what its requested inputs add (`inputs`), or everything its targets need for the effects of those inputs (`targets`). Each half is its own memo entry, so an owner asked again with a grown input set re-derives only the input half while the target half stays held under the effects that are still the same.
 * @see ../🟦️.ts
 * @see ../../📥️inference/🔎️owner-discovery/🟨️.mjs `discoverBuildOwnerAdmissionFactsV1` */
export type OwnerQuestionV1={readonly half:"inputs";readonly inputs:readonly string[]}|{readonly half:"targets";readonly effects:BuildOwnerInputEffectsV1};

/** 🔑️ The memo suffix of one half of the question of an owner: the owner first (its entries are found by it), then the half with the targets and the inputs or the effects it depends on. */
export function ownerQuestionSuffixV1(owner:string,targets:readonly string[],question:OwnerQuestionV1):string{
  return owner+"\0"+JSON.stringify(question.half==="inputs"?["inputs",targets,question.inputs]:["targets",targets,question.effects]);
}

/** 🧮️ Answers the question of an owner from its two halves: the input half first (skipped without requested inputs), then the target half for the effects the input half names, joined by `merge`. */
export async function askOwnerHalvesV1<F extends {readonly inputEffects?:BuildOwnerInputEffectsV1}>(input:{readonly inputs:readonly string[];readonly empty:BuildOwnerInputEffectsV1;readonly ask:(question:OwnerQuestionV1)=>Promise<F>;readonly merge:(base:F,input:F|undefined)=>F}):Promise<F>{
  const inputs=input.inputs.length>0?await input.ask({half:"inputs",inputs:input.inputs}):undefined;
  return input.merge(await input.ask({half:"targets",effects:inputs?.inputEffects??input.empty}),inputs);
}
