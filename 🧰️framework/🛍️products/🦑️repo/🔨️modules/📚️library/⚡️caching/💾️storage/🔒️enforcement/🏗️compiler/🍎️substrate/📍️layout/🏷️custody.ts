import {closeSync,existsSync,openSync,writeSync} from "node:fs";
import {join} from "node:path";

/** 🏷️ The file inside an image directory that records its custody as published; it lives and dies with the image, whatever the idle sweep does to the lease rows. */
export const COMPILER_IMAGE_CUSTODY_RECORD_V1="custody.json";

/** 🔖️ Whether the image directory records its custody as published: only an explicit retirement of the image (removing its directory) ends it, never the retirement of idle lease rows. */
export const compilerImageCustodyRecordedV1=(directory:string):boolean=>existsSync(join(directory,COMPILER_IMAGE_CUSTODY_RECORD_V1));

/** 📌️ Records the custody of a committed image as published, once; an existing record is kept. Returns whether it was written now.
 * @see ../♻️retire/💀️birth.ts */
export function recordCompilerImageCustodyV1(directory:string):boolean{
 let descriptor:number;
 try{descriptor=openSync(join(directory,COMPILER_IMAGE_CUSTODY_RECORD_V1),"wx");}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return false;throw error;}
 try{writeSync(descriptor,JSON.stringify({version:1,custody:"published"})+"\n");}finally{closeSync(descriptor);}
 return true;
}
