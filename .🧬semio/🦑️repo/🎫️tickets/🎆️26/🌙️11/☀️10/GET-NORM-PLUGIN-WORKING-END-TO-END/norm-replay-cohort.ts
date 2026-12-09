import { playReplayTargets } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🟦️.ts";

const cohorts = new Map([
  ["root", "norm"],
  ["energy", "norm-energy"],
  ["eurocode", "norm-eurocode"],
  ["materials", "norm-eurocode-materials"],
  ["structural", "norm-eurocode-structural"],
]);

/** 🎯️ The exact component cohort admitted by an explicit replay scope. */
export function normReplayComponentsV1(scope:string|undefined):readonly string[] {
 if(scope===undefined||scope==="full")return [...cohorts.values()];
 const id=cohorts.get(scope);
 if(id===undefined)throw Error("Unknown Norm replay cohort");
 return [id];
}

/** 🛂️ Refuses routes outside the selected cohort, including empty and repeated selections. */
export function selectNormReplayCohortV1(scope:string|undefined,ids:readonly string[]):readonly string[] {
 const components=normReplayComponentsV1(scope),allowed=new Set(playReplayTargets("standards",components).map(target=>target.variant));
 if(ids.length===0||new Set(ids).size!==ids.length||ids.some(id=>!allowed.has(id)))throw Error("Distinct Norm routes within the selected replay cohort are required");
 return components;
}

/** 🔒️ Verifies an isolated module root contains exactly its selected components and declared support. */
export function requireNormReplayContentsV1(entries:readonly string[],components:readonly string[],support:readonly string[]):void {
 const allowed=new Set([...components,...support]);
 if(entries.some(entry=>!allowed.has(entry))||components.some(entry=>!entries.includes(entry)))throw Error("Replay module root contains unselected or missing components");
}
