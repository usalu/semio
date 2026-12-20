import {execFile} from "node:child_process";
import {readFileSync,statSync} from "node:fs";
import {join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {nativeImageRootV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {createNativeImageExecRunnerV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts";
import {attachNativeImageV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts";

/** 📏️ The geometry a compiler image is declared to have: its filesystem size and its physical envelope. */
export type DeclaredCompilerImageGeometryV1=Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>;

const FILESYSTEM_CHECK_MILLISECONDS=600000;

/** 🪞️ Whether a filesystem is mounted at the image root of the directory: its device differs from the directory's own. */
export function compilerImageMountedV1(directory:string):boolean{
 try{return statSync(nativeImageRootV1(directory)).dev!==statSync(directory).dev;}catch{return false;}
}

/** 📏️ Whether the image receipt of the directory (`image.json`) records exactly the declared geometry; an unreadable or malformed receipt is a different geometry. */
export function compilerImageGeometryMatchesV1(directory:string,declared:DeclaredCompilerImageGeometryV1):boolean{
 try{
  const receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as {filesystemBytes?:unknown;maximumPhysicalBytes?:unknown};
  return receipt.filesystemBytes===declared.filesystemBytes&&receipt.maximumPhysicalBytes===declared.maximumPhysicalBytes;
 }catch{return false;}
}

/** 🔗️ Attaches an unmounted image at its image root and tells whether it is mounted there afterwards; a cancellation propagates, any other refusal means the image is not attachable. */
export async function attachCompilerImageV1(directory:string,control:ResourceLeaseControl):Promise<boolean>{
 checkResourceLeaseControl(control);
 if(compilerImageMountedV1(directory))return true;
 try{await attachNativeImageV1(createNativeImageExecRunnerV1({signal:control.signal,timeout:FILESYSTEM_CHECK_MILLISECONDS}),nativeImageRootV1(directory),join(directory,"fixed.dmg"));}
 catch{control.signal.throwIfAborted();return false;}
 return compilerImageMountedV1(directory);
}

function run(program:string,args:readonly string[],control:ResourceLeaseControl):Promise<Readonly<{status:number|null;stdout:string}>>{
 return new Promise(done=>execFile(program,[...args],{encoding:"utf8",timeout:FILESYSTEM_CHECK_MILLISECONDS,signal:control.signal},(error,stdout)=>{
  const code=(error as {code?:unknown}|null)?.code;
  done({status:error===null?0:typeof code==="number"?code:null,stdout});
 }));
}

/** 🩻️ Whether a successful filesystem check names a physical disk device. */
export function compilerCheckHealthyV1(device:string|undefined,status:number|null):boolean{return device!==undefined&&/^\/dev\/disk[0-9]+s[0-9]+$/u.test(device)&&status===0;}

async function compilerImageCheckV1(directory:string,control:ResourceLeaseControl):Promise<boolean|undefined>{
 checkResourceLeaseControl(control);
 const listing=await run("/bin/df",["-P",nativeImageRootV1(directory)],control);
 control.signal.throwIfAborted();
 const device=listing.status===0?listing.stdout.trim().split("\n").pop()?.split(/\s+/u)[0]:undefined;
 if(device===undefined||!/^\/dev\/disk[0-9]+s[0-9]+$/u.test(device))return undefined;
 const check=await run("/sbin/fsck_apfs",["-n","-l",device],control);
 control.signal.throwIfAborted();
 return check.status===null?undefined:compilerCheckHealthyV1(device,check.status);
}

/** 🩺️ Conservatively retains an image when its read-only filesystem check cannot decide. */
export async function compilerImageHealthyV1(directory:string,control:ResourceLeaseControl):Promise<boolean>{return await compilerImageCheckV1(directory,control)!==false;}
/** 🔐️ Requires a completed successful read-only check before shared recovery. */
export async function compilerImageVerifiedHealthyV1(directory:string,control:ResourceLeaseControl):Promise<boolean>{return await compilerImageCheckV1(directory,control)===true;}
