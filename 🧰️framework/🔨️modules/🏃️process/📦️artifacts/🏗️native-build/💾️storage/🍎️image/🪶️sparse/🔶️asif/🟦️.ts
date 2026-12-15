import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nativeImageAsifMagicV1,nativeImageAsifSupportedV1,nativeImageDarwinMajorV1,nativeImageIsAsifFileV1}from"../../../🪪️backing/🟦️.ts";
import schema from"../🧬️schema/🔣️.json" with { type: "json" };
import imageSchema from"../../../🧬️schema/🔣️.json" with { type: "json" };
import{nativeImageSeededCreateArgumentsV1}from"../../🤫️silence/🟦️.ts";
import{nativeImageHdiutilProgramV1}from"../../🛠️hdiutil/🟦️.ts";
import{nativeImageGrowRetryV1,nativeImageSparseGrowArgumentsV1}from"../🟦️.ts";
const asif=schema.definitions.Protocol.const.asif,unit=imageSchema.definitions.ImageProtocol.const.unitBytes;
/** 🔶️ The authored protocol of the ASIF birth.
 * @see ../🧬️schema/🔣️.json */
export const NATIVE_IMAGE_ASIF_V1=asif;
export{nativeImageAsifMagicV1,nativeImageAsifSupportedV1,nativeImageDarwinMajorV1,nativeImageIsAsifFileV1};
const fill=(template:readonly string[],values:Readonly<Record<string,string>>):string[]=>template.map(part=>part.replace(/<([A-Za-z]+)>/gu,(_,key)=>values[key]??_));
/** 🔶️ The closed `diskutil image create from` arguments that convert one image to ASIF; source and destination may be the same file (conversion in place). */
export const nativeImageAsifConvertArgumentsV1=(source:string,destination:string):readonly string[]=>Object.freeze(fill(asif.convertArguments,{source,destination}));
/** 🔶️ The closed `diskutil image resize` arguments that stretch a detached ASIF image to `bytes` (whole mebibytes) without writing a byte. */
export const nativeImageAsifResizeArgumentsV1=(bytes:number,image:string):readonly string[]=>Object.freeze(fill(asif.resizeArguments,{size:String(bytes/unit)+"m",image}));
/** 🔶️ One command of a birth: the program and its closed arguments. */
export type NativeImageBirthStepV1=Readonly<{program:string;args:readonly string[]}>;
/** 🔶️ The ordered commands that bring one fresh image to its declared size: the legacy birth is the seeded `hdiutil create` and the `hdiutil resize`; the ASIF birth seeds an UDRW staging image in `staging` (a host directory of its own, never the image directory), converts it to the image, and stretches it with `diskutil image resize` (offline, never writing a byte); the staging image is removed by the caller after the steps. Pure; the Python oracle of the tests agrees. */
export function nativeImageBirthPlanV1(input:Readonly<{asif:boolean;filesystemBytes:number;image:string;seed:string;staging:string}>):Readonly<{steps:readonly NativeImageBirthStepV1[];stagingImage:string|null}>{
 const stagingImage=input.asif?join(input.staging,asif.stagingName):null,target=stagingImage??input.image,legacyGrow=nativeImageSparseGrowArgumentsV1(input.filesystemBytes,input.image);
 const seeded={program:nativeImageHdiutilProgramV1,args:nativeImageSeededCreateArgumentsV1(input.filesystemBytes,target,input.seed)};
 if(stagingImage===null)return Object.freeze({steps:Object.freeze([seeded,...legacyGrow===null?[]:[{program:nativeImageHdiutilProgramV1,args:legacyGrow}]]),stagingImage});
 const stretched=nativeImageSparseGrowArgumentsV1(input.filesystemBytes,input.image)===null?[]:[{program:asif.program,args:nativeImageAsifResizeArgumentsV1(input.filesystemBytes,input.image)}];
 return Object.freeze({steps:Object.freeze([seeded,{program:asif.program,args:nativeImageAsifConvertArgumentsV1(stagingImage,input.image)},...stretched]),stagingImage});
}
/** 🔶️ Runs the steps of a birth in order through `run` (the stretch steps again while `hdiutil` or `diskutil` answers the busy status of the grow retry) and removes the private staging directory of the host, also after a failure. The platform decides `asif` once, by {@link nativeImageAsifSupportedV1}. */
export async function runNativeImageBirthV1(input:Readonly<{asif:boolean;filesystemBytes:number;image:string;seed:string}>,run:(program:string,args:readonly string[])=>Promise<unknown>,ports:Readonly<{makeStaging?:()=>string;removeStaging?:(directory:string)=>void;pause?:(milliseconds:number)=>Promise<void>}>={}):Promise<void>{
 const staging=input.asif?(ports.makeStaging??(()=>mkdtempSync(join(tmpdir(),asif.stagingPrefix))))():"";
 try{
  const plan=nativeImageBirthPlanV1({...input,staging});
  for(const [index,step] of plan.steps.entries())if(index===0)await run(step.program,step.args);else await nativeImageGrowRetryV1(async()=>{await run(step.program,step.args);},ports.pause);
 }finally{if(staging!=="")(ports.removeStaging??(directory=>rmSync(directory,{recursive:true,force:true})))(staging);}
}
