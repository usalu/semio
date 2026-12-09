import{nativeImageAttachFallbackOfV1,nativeImageAttachProgramV1}from"../👤️owners/🟦️.ts";
import{cachedStorageKitVerdictV1,nativeImageIsAsifV1,refuseStorageKitWedgedV1}from"../🩺️storagekit/🟦️.ts";
/** 🛠️ The single place that names the macOS disk-image tool; every other module receives the program and its closed environment from here. See https://ss64.com/mac/hdiutil.html */
export const nativeImageHdiutilProgramV1="/usr/bin/hdiutil";

const environment=Object.freeze({PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"});
/** 🧾️ Builds the owned command data of one image tool invocation: the closed program (`diskutil` for the `image` verb family that attaches through the UNMAP-capable stack, `hdiutil` for everything else), the caller's arguments and a locale-free environment. See https://ss64.com/mac/diskutil.html */
export function nativeImageHdiutilCommandV1(args:readonly string[],cwd:string):Readonly<{program:string;args:readonly string[];cwd:string;env:Readonly<Record<string,string>>}>{
 const fallback=args[0]==="image"&&args[1]==="attach"&&cachedStorageKitVerdictV1()==="wedged"?nativeImageAttachFallbackOfV1(args):undefined;
 if(fallback!==undefined){if(nativeImageIsAsifV1(fallback.image))throw refuseStorageKitWedgedV1(fallback.image);return Object.freeze({program:fallback.program,args:fallback.args,cwd,env:environment});}
 return Object.freeze({program:args[0]==="image"?nativeImageAttachProgramV1:nativeImageHdiutilProgramV1,args:Object.freeze([...args]),cwd,env:environment});}
