export {GENERATION_MESSAGES_V1,renderGenerationMessageV1,describeUnavailableProjectV1} from "../🔌️load/🟨️.mjs";
/** ⏱️ Formats the age of a sealed generation. */
export function generationAgeTextV1(seconds:number):string;
/** 📣️ Announces the admitted current generation through its caller's diagnostic writer. */
export function announceCurrentCatalogueV1(result:Readonly<{generation:number;owners:number;modifiedMs:number|null;stale:boolean}>,say:(key:"stale"|"current"|"sealedAge",fields:Readonly<Record<string,string|number>>)=>void,now?:number):void;
