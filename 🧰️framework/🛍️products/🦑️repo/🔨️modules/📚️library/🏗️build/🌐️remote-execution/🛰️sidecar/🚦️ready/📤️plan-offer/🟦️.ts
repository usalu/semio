import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📤️ The declared policy of the lean offer of a sealed graph plan.
 * @see ./🧬️schema/🔣️.json */
export const PLAN_OFFER_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type PlanOfferSkipV1=(typeof PLAN_OFFER_POLICY_V1.skips)[number];
export type PlanOfferDecisionV1=Readonly<{action:"offer";limitMegabytes:number}>|Readonly<{action:"skip";reason:PlanOfferSkipV1;limitMegabytes:number}>;
export type PlanOfferRequestV1=Readonly<{arguments:readonly string[];signal:AbortSignal}>;
export type PlanOfferOutcomeV1="offered"|"failed"|"cancelled"|"no-port"|PlanOfferSkipV1;

/** 📏️ The resident megabytes a publication may reach on a machine whose plan ceiling is `ceilingMegabytes`. */
export const planOfferLimitMegabytesV1=(ceilingMegabytes:number):number=>Math.floor(ceilingMegabytes*PLAN_OFFER_POLICY_V1.publishCeilingBasisPoints/10000);

/** 🧮️ Whether a stage that ended with success has a plan that its own read could not offer: only a repo stage that plans (`run-many`) and whose measured peak reached the limit of a publication.
 * @see ./🧪️tests/🟦️.ts */
export function planOfferDecisionV1(input:Readonly<{kind:string;arguments:readonly string[];peakMegabytes:number|null;ceilingMegabytes:number}>):PlanOfferDecisionV1{
 const P=PLAN_OFFER_POLICY_V1,limitMegabytes=planOfferLimitMegabytesV1(input.ceilingMegabytes);
 if(input.kind!==P.planKind||input.arguments[0]!==P.planCommand)return Object.freeze({action:"skip",reason:"not-plan",limitMegabytes});
 if(input.peakMegabytes===null||!(input.peakMegabytes>0))return Object.freeze({action:"skip",reason:"no-peak",limitMegabytes});
 return input.peakMegabytes>=limitMegabytes?Object.freeze({action:"offer",limitMegabytes}):Object.freeze({action:"skip",reason:"within-bound",limitMegabytes});
}

/** 🗣️ A bilingual line of the offer: `key` names the text of the schema. */
export function planOfferLineV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,string|number>>):string{
 const texts=schema.definitions.Texts.const,line=(language:"en"|"de")=>Object.entries(fields).reduce((text,[name,value])=>text.replaceAll(`{${name}}`,String(value)),texts[language][key]);
 return`${line("en")} / ${line("de")}`;
}

/** 📤️ Offers the sealed plan of a finished plan stage when its read was too large to publish it: runs `offer` (the exit code of the lean run, `0` is success) once, tells the outcome in both languages, never throws and never changes the verdict of the stage. Without a port nothing is offered.
 * @see ./🧪️tests/🟦️.ts */
export async function offerPlanV1(input:Readonly<{stage:string;kind:string;arguments:readonly string[];peakMegabytes:number|null;ceilingMegabytes:number;signal:AbortSignal;offer?:(request:PlanOfferRequestV1)=>Promise<number>;say:(line:string)=>void}>):Promise<PlanOfferOutcomeV1>{
 const decision=planOfferDecisionV1(input);
 if(decision.action==="skip")return decision.reason;
 if(input.offer===undefined)return"no-port";
 const shown=input.arguments.join(" ");
 try{
  input.say(planOfferLineV1("offering",{stage:input.stage,arguments:shown,peak:Math.round(input.peakMegabytes!),limit:decision.limitMegabytes}));
  const exit=await input.offer({arguments:input.arguments,signal:input.signal});
  if(input.signal.aborted){input.say(planOfferLineV1("cancelled",{stage:input.stage,arguments:shown}));return"cancelled";}
  if(exit!==0){input.say(planOfferLineV1("failed",{stage:input.stage,arguments:shown,reason:`exit ${exit}`}));return"failed";}
  input.say(planOfferLineV1("offered",{stage:input.stage,arguments:shown}));
  return"offered";
 }catch(error){
  if(input.signal.aborted){input.say(planOfferLineV1("cancelled",{stage:input.stage,arguments:shown}));return"cancelled";}
  input.say(planOfferLineV1("failed",{stage:input.stage,arguments:shown,reason:String((error as Error).message).slice(0,200)}));
  return"failed";
 }
}
