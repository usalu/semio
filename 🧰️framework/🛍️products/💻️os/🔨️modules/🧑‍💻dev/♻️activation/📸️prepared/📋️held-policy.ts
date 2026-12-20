import schema from "./🧬️held-policy.json" with {type:"json"};
const policy=schema.definitions.Policy.const;
const requiresCompleteScope=(scope?:string):boolean=>scope!==undefined&&policy.completeSourceCutScopes.includes(scope);
/** 🧩️ Requires the declared held boot to succeed before activation. */
export function preparedBootCompleteV1(variant:string,failed:number,scope?:string):boolean {
 return failed===0||!(policy.completeBootVariants.includes(variant)||requiresCompleteScope(scope));
}
/** 🔒️ Requires every component of a held boot to be staged exactly once and current. */
export function preparedActivationCompleteV1(variant:string,selected:readonly string[],session:readonly string[],prepared:readonly string[],sources:readonly string[],scope?:string):boolean {
 if(!policy.completeCurrentVariants.includes(variant)&&!requiresCompleteScope(scope))return true;
 const wanted=new Set(selected),seen=new Set(session),ready=new Set(prepared);
 return wanted.size>0&&wanted.size===selected.length&&seen.size===session.length&&ready.size===prepared.length
  &&selected.length===session.length&&selected.length===prepared.length&&sources.length===session.length
  &&selected.every(id=>seen.has(id)&&ready.has(id))&&sources.every(source=>source==="current");
}
