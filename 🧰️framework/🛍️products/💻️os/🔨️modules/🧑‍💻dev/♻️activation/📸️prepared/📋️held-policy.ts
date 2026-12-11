import schema from "./🧬️held-policy.json" with {type:"json"};
const policy=schema.definitions.Policy.const;
/** 🧩️ Requires the declared held boot to succeed before activation. */
export function preparedBootCompleteV1(variant:string,failed:number):boolean{return !policy.completeBootVariants.includes(variant)||failed===0;}
/** 🔒️ Requires every selected CAD component to be staged exactly once and current. */
export function preparedActivationCompleteV1(variant:string,selected:readonly string[],session:readonly string[],prepared:readonly string[],sources:readonly string[]):boolean{if(!policy.completeCurrentVariants.includes(variant))return true;const wanted=new Set(selected),seen=new Set(session),ready=new Set(prepared);return wanted.size===selected.length&&seen.size===session.length&&ready.size===prepared.length&&selected.length===session.length&&selected.length===prepared.length&&sources.length===session.length&&selected.every(id=>seen.has(id)&&ready.has(id))&&sources.every(source=>source==="current");}
