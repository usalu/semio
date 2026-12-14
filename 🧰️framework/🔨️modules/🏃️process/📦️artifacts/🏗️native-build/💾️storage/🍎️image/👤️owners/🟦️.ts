import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
import{realpathSync}from"node:fs";
import imageSchema from"../../🧬️schema/🔣️.json" with { type: "json" };
import{nativeImageProgramV1}from"../🛠️hdiutil/🟦️.ts";
const protocol=imageSchema.definitions.ImageProtocol.const;
/** 🔗️ Names the program that attaches an image: `diskutil image attach` runs the UNMAP-capable disk image stack, so blocks the volume frees return to the host, which the legacy `hdiutil attach` stack never does. See https://ss64.com/mac/diskutil.html */
export const nativeImageAttachProgramV1:string=protocol.attachProgram;
/** 🔗️ Builds the closed `diskutil image attach` argument list; owners stay on so nested images can attach inside persistent parents. */
export function nativeImageAttachArgumentsV1(root:string,image:string):readonly string[]{return Object.freeze([...protocol.attachArguments,protocol.attachMountPointFlag,root,image]);}
/** 🔗️ The one attach command of the codebase: `diskutil image attach` (the UNMAP-capable stack) or, while StorageKit does not answer, `hdiutil attach` with the same mount point, hiding and owners. */
export function nativeImageAttachCommandV1(root:string,image:string,fallback:boolean):Readonly<{program:string;args:readonly string[]}>{return Object.freeze(fallback?{program:nativeImageProgramV1(protocol.attachFallbackProgram),args:Object.freeze([...protocol.attachFallbackArguments as string[],protocol.attachFallbackMountPointFlag as string,root,image])}:{program:protocol.attachProgram as string,args:nativeImageAttachArgumentsV1(root,image)});}
/** 🔁️ The `hdiutil` form of a `diskutil image attach ... --mountPoint <root> <image>` argument list (`undefined` for any other list). */
export function nativeImageAttachFallbackOfV1(args:readonly string[]):Readonly<{program:string;args:readonly string[];image:string}>|undefined{
 const flag=args.indexOf(protocol.attachMountPointFlag);
 if(args[0]!=="image"||args[1]!=="attach"||flag<0||args.length!==flag+3)return undefined;
 const command=nativeImageAttachCommandV1(args[flag+1]!,args[flag+2]!,true);return Object.freeze({...command,image:args[flag+2]!});
}
/** 🔍️ Resolves the innermost mount that hosts `directory` from `mount` output, without a runtime library. */
export function nativeImageHostMountV1(mountOutput:string,directory:string):Readonly<{mountPoint:string;flags:readonly string[];owners:boolean}>{return nativeImageHostMountOfV1(mountOutput,realpathSync(directory));}
/** 🖼️ Resolves the innermost mount of an already canonical absolute path from `mount` output. */
export function nativeImageHostMountOfV1(mountOutput:string,real:string):Readonly<{mountPoint:string;flags:readonly string[];owners:boolean}>{
 let best:{mountPoint:string;flags:string[]}|undefined;
 for(const line of mountOutput.split("\n")){const row=/^\S+ on (.+) \(([^()]*)\)$/u.exec(line);if(!row)continue;const mountPoint=row[1]!;if(mountPoint!==real&&!real.startsWith(mountPoint==="/"?"/":mountPoint+"/"))continue;if(!best||mountPoint.length>best.mountPoint.length)best={mountPoint,flags:row[2]!.split(",").map(flag=>flag.trim())};}
 if(!best)throw Error("Hosting mount of the Native image directory not found in the mount table");
 return Object.freeze({mountPoint:best.mountPoint,flags:Object.freeze(best.flags),owners:!best.flags.includes(protocol.mountWithoutOwnersFlag)});
}
/** 🛑️ Refuses attachment on a hosting volume mounted without owners and identifies that volume. */
export function requireNativeImageHostOwnersV1(mountOutput:string,directory:string,modeledParentMount?:string):void{
 const host=nativeImageHostMountV1(mountOutput,directory);
 if(host.owners)return;
 if(host.mountPoint===modeledParentMount)throw Error("Nested Native image cannot attach inside the parent mounted without owners at "+host.mountPoint+"; once, while no process uses it, run `/usr/bin/hdiutil detach "+host.mountPoint+"` and rerun `repo`, which re-attaches the parent canonically with owners on");
 throw refuseNativeBuildV1("invalid","storage.native-image-cannot-attach-on-the-volume",{mountPoint:String(host.mountPoint)});
}
