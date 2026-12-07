import type {WithheldProjectV1} from "../🔌️load/🟨️.mjs";
export {GENERATION_MESSAGES_V1,renderGenerationMessageV1,describeUnavailableProjectV1} from "../🔌️load/🟨️.mjs";
/** ⏱️ Formats the age of a sealed generation. */
export function generationAgeTextV1(seconds:number):string;
/** 📣️ Announces the admitted current generation through its caller's diagnostic writer. */
export function announceCurrentCatalogueV1(result:Readonly<{generation:number;owners:number;modifiedMs:number|null;stale:boolean}>,say:(key:"stale"|"current"|"sealedAge",fields:Readonly<Record<string,string|number>>)=>void,now?:number):void;
/** 🧾️ The fields of the message that words one withheld project: project, declaring source, the projects it waits for, the start of the digest and the one-line reason. */
export function withheldFieldsV1(row:WithheldProjectV1):Readonly<{project:string;source:string;target:string;sha:string;reason:string}>;
