import {lstatSync,mkdirSync} from "node:fs";
import {createNativeDirectoryMeterV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,texts=schema.definitions.Texts.const;
const fill=(row:{en:string;de:string},values:Record<string,string|number>):string=>[row.en,row.de].map(text=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]))).join(" / ");

/** 🧊️ The declared protocol of the host store directory (single source: the sibling schema document, definition `Protocol`).
 * @see ./🧬️schema/🔣️.json */
export const CAS_VOLUME_PROTOCOL_V1=Object.freeze(JSON.parse(JSON.stringify(protocol)) as typeof protocol);
/** 🔭️ What is observed at the store root: nothing, a plain directory, or anything else (a link or a file). */
export type CasVolumeFactsV1=Readonly<{root:"absent"|"directory"|"other"}>;
/** 🛠️ The one step a plan may take. */
export type CasVolumeActionV1="create-root";
/** 🚫️ The only refusal. */
export type CasVolumeRefusalV1="unsafe-root";
/** 🗺️ The plan of one observation. */
export type CasVolumePlanV1=Readonly<{outcome:"ready"|"change"|"refused";actions:readonly CasVolumeActionV1[];refusal:CasVolumeRefusalV1|null}>;
/** 🔌️ What a caller offers: where lines go and the cancellation. */
export type CasVolumePortsV1=Readonly<{say(line:string):void;signal:AbortSignal}>;

/** 📣️ The bilingual line of one outcome. */
export const casVolumeTextV1=(name:keyof typeof texts,values:Record<string,string|number>):string=>fill(texts[name],values);

/** 🗺️ The plan of one observation: create an absent root, leave a directory, refuse everything else. */
export function casVolumePlanV1(facts:CasVolumeFactsV1):CasVolumePlanV1{
 if(facts.root==="other")return {outcome:"refused",actions:[],refusal:"unsafe-root"};
 return facts.root==="absent"?{outcome:"change",actions:["create-root"],refusal:null}:{outcome:"ready",actions:[],refusal:null};
}

/** 🔭️ Observes the root without following links or touching it. */
export function observeCasVolumeV1(root:string):CasVolumeFactsV1{
 try{return {root:lstatSync(root).isDirectory()?"directory":"other"};}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return {root:"absent"};throw error;}
}

/** 📏️ The meter over the store directory: admissions are charged against the measured tree up to the declared budget. */
export const createCasVolumeMeterV1=(root:string,capacityBytes:number=protocol.budget.capacityBytes)=>createNativeDirectoryMeterV1({root,filesystemBytes:capacityBytes,maximumPhysicalBytes:capacityBytes});

/** 🧊️ Makes sure the host store is a plain directory and says so in both languages; a link or file is left alone. */
export async function ensureCasVolumeV1(root:string,ports:CasVolumePortsV1):Promise<CasVolumePlanV1>{
 ports.signal.throwIfAborted();
 const plan=casVolumePlanV1(observeCasVolumeV1(root)),gib=Math.round(protocol.budget.capacityBytes/1073741824);
 if(plan.refusal!==null){ports.say(casVolumeTextV1(plan.refusal,{root}));return plan;}
 if(plan.actions.length>0){ports.say(casVolumeTextV1("creating",{root}));mkdirSync(root,{recursive:true});}
 ports.say(casVolumeTextV1("ready",{root,gib}));
 return plan;
}
