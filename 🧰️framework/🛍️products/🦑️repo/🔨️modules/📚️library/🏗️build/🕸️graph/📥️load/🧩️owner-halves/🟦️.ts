import type {BuildOwnerCommandResourcesV1,BuildOwnerInputEffectsV1} from "../../🚪️admission/🟦️.ts";

/** 🧩️ One half of the question an owner is asked: what its requested inputs add (`inputs`), what the command of one target reads (`commands`: its closure and the modules it imports, derived for that target alone so a target that joins the request reuses the halves of the others), or everything its targets need for the effects of those inputs and the resources of those commands (`targets`). Each half is its own memo entry, so an owner whose command closure moved re-derives the command half only while the target half stays held under the resources that are still the same.
 * @see ../🟦️.ts
 * @see ../../📥️inference/🔎️owner-discovery/🟨️.mjs `discoverBuildOwnerAdmissionFactsV1` */
export type OwnerQuestionV1={readonly half:"inputs";readonly inputs:readonly string[]}|{readonly half:"commands";readonly target:string}|{readonly half:"targets";readonly effects:BuildOwnerInputEffectsV1;readonly commands:BuildOwnerCommandResourcesV1};

/** 🔑️ The memo suffix of one half of the question of an owner: the owner first (its entries are found by it), then the half with the targets and the inputs, the target or the effects and command resources it depends on. */
export function ownerQuestionSuffixV1(owner:string,targets:readonly string[],question:OwnerQuestionV1):string{
  return owner+"\0"+JSON.stringify(question.half==="inputs"?["inputs",targets,question.inputs]:question.half==="commands"?["commands",[question.target]]:["targets",targets,question.effects,question.commands]);
}

/** 🧮️ Answers the question of an owner from its halves: the input half first (skipped without requested inputs), then the command half of each target, then the target half for the effects the input half names and the resources the command halves name, joined by `merge`.
 * @see ../../📥️inference/🔎️owner-discovery/🧪️tests/✂️split-halves/🟦️.ts */
export async function askOwnerHalvesV1<F extends {readonly inputEffects?:BuildOwnerInputEffectsV1}>(input:{readonly inputs:readonly string[];readonly targets:readonly string[];readonly empty:BuildOwnerInputEffectsV1;readonly ask:(question:OwnerQuestionV1)=>Promise<F>;readonly merge:(base:F,input:F|undefined,commands:readonly F[])=>F;readonly resourcesOf:(commands:readonly F[])=>BuildOwnerCommandResourcesV1}):Promise<F>{
  const inputs=input.inputs.length>0?await input.ask({half:"inputs",inputs:input.inputs}):undefined,commands:F[]=[];
  for(const target of input.targets)commands.push(await input.ask({half:"commands",target}));
  return input.merge(await input.ask({half:"targets",effects:inputs?.inputEffects??input.empty,commands:input.resourcesOf(commands)}),inputs,commands);
}
