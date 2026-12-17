import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const IMAGE_INTEGRITY_V1=schema.definitions.Policy.const;
type MessageKeyV1=keyof typeof IMAGE_INTEGRITY_V1.messages;

/** 🗣️ One bilingual line of the policy, both languages joined because a run never assumes one. */
export function imageIntegrityTextV1(key:MessageKeyV1,values:Readonly<Record<string,string|number>>={}):string{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 const row=IMAGE_INTEGRITY_V1.messages[key];
 return fill(row.en)+" / "+fill(row.de);
}

/** 🛑️ What a writer may grow a sparse image by: the host free bytes above the reserve. */
export type ImageGrowthVerdictV1=Readonly<{admitted:boolean;headroomBytes:number;line:string}>;

/** 🛑️ Admits the growth of a sparse image only while `needBytes` fit into `hostFreeBytes` minus `reserveBytes`, so an image can never claim the blocks its backing volume no longer has. Pure. */
export function admitImageGrowthV1(input:Readonly<{hostFreeBytes:number;reserveBytes:number;needBytes:number}>):ImageGrowthVerdictV1{
 const headroomBytes=Math.max(0,input.hostFreeBytes-input.reserveBytes),admitted=input.needBytes<=headroomBytes;
 const values={need:formatDiskBytesV1(input.needBytes),free:formatDiskBytesV1(input.hostFreeBytes),reserve:formatDiskBytesV1(input.reserveBytes),headroom:formatDiskBytesV1(headroomBytes)};
 return Object.freeze({admitted,headroomBytes,line:imageIntegrityTextV1(admitted?"admitted":"refused",values)});
}

/** 🩻️ The corruption symptom an error names (its code), or `undefined` for an error that proves nothing about the image. */
export function imageCorruptionSymptomV1(error:unknown):string|undefined{
 const code=(error as {code?:unknown})?.code;
 return typeof code==="string"&&IMAGE_INTEGRITY_V1.symptomCodes.includes(code)?code:undefined;
}

/** 🔌️ What the probe of one mounted image needs: a plain create-and-remove inside it and, when the platform has one, a read-only filesystem check. */
export type ImageIntegrityPortsV1=Readonly<{
  createProbe(id:string):Promise<void>;
  check?(id:string):Promise<"clean"|"damaged"|"unknown">;
}>;

/** 🩺️ Says whether a mounted image is intact: `undefined`, or the symptom of the first sign of corruption (an error code on a plain create, or `fsck` for a failed check). */
export async function probeImageIntegrityV1(id:string,ports:ImageIntegrityPortsV1):Promise<string|undefined>{
 try{await ports.createProbe(id);}catch(error){const symptom=imageCorruptionSymptomV1(error);if(symptom!==undefined)return symptom;}
 return await ports.check?.(id).catch(()=>"unknown" as const)==="damaged"?"fsck":undefined;
}

/** 🩹️ Probes each image and retires a corrupt one whole through the port so that the next opener births it again (the content of every image is derived); a retirement that cannot run now is a warning, never a failed collection. Returns the ids found corrupt. */
export async function healCorruptImagesV1(input:Readonly<{ids:readonly string[];ports:ImageIntegrityPortsV1;retire(id:string):Promise<Readonly<{retired:boolean;message?:string}>>;write(line:string):void;signal?:AbortSignal}>):Promise<readonly string[]>{
 const corrupt:string[]=[];
 for(const id of input.ids){
  input.signal?.throwIfAborted();
  const symptom=await probeImageIntegrityV1(id,input.ports);
  if(symptom===undefined)continue;
  corrupt.push(id);
  input.write(imageIntegrityTextV1("corrupt",{id,symptom}));
  const outcome=await input.retire(id).catch(error=>{if(input.signal?.aborted)throw error;return{retired:false,message:String((error as Error).message)};});
  input.write(outcome.retired?imageIntegrityTextV1("healed",{id}):imageIntegrityTextV1("unhealed",{id,symptom,reason:outcome.message??"-"}));
 }
 return Object.freeze(corrupt);
}
