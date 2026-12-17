import { isAbsolute, relative, resolve, sep } from "node:path";
import { freeSpaceSyncV1 } from "../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";

type Facts=Readonly<{volume:string;root:string;path:string;availableBytes:number|null}>;
/** 💽️ Preserves an actual Products write refusal and its originating operating-system error. */
export function productsPublicationFailureV1(error:unknown,facts:Facts):unknown{
 if(facts.volume!=="products"||!error||typeof error!=="object"||!("code" in error)||error.code!=="ENOSPC")return error;
 return Object.assign(new Error(`Products publication ran out of space writing ${facts.path} (${facts.availableBytes===null?"free space unknown":`${facts.availableBytes} bytes available`})`,{cause:error}),{code:"ENOSPC",...facts});
}
/** 📍️ Attributes a path-bearing refusal only to the actual held Products root. */
export function productsPathFailureV1(error:unknown,root:string):unknown{
 if(error&&typeof error==="object"&&"volume" in error&&error.volume==="products"&&"root" in error&&error.root===root)return error;
 if(!error||typeof error!=="object"||!("path" in error)||typeof error.path!=="string"||!isAbsolute(error.path))return error;
 const path=resolve(error.path),distance=relative(root,path);
 if(distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))return error;
 return productsWriteFailureV1(error,root,path);
}
/** 🧾️ Adds best-effort filesystem facts without masking the original failure. */
export function productsWriteFailureV1(error:unknown,root:string,path:string):unknown{
 if(!error||typeof error!=="object"||!("code" in error)||error.code!=="ENOSPC")return error;
 let availableBytes:number|null=null;
 try{availableBytes=freeSpaceSyncV1(root)?.availableBytes??null;}catch{}
 return productsPublicationFailureV1(error,{volume:"products",root,path,availableBytes});
}
