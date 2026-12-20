import {lstat,realpath} from "node:fs/promises";
import {dirname,join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1,nativeDirectoryProtocolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../📦️budget/🟦️.ts";
import {nativeStorageBackendOfDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {nativeImageMountedCaseSensitiveV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts";
import {repositoryAdoptableDarwinCompilerPlacementV1} from "./🍎️substrate/📍️layout/⚓️active.ts";
import substrate from "./🍎️substrate/🧬️schema/🔣️.json" with {type:"json"};

/** 🪢️ Whether a case-sensitive funded mounted lane stands beside the original compiler partition, so a case-folding original is no obstacle: the lane proves its own case mode when it is opened. */
export const repositoryCompilerLanePresentV1=(workspace:string):boolean=>repositoryAdoptableDarwinCompilerPlacementV1(workspace)!==undefined;

/** 🔠️ Refuses an incompatible Darwin compiler backing before capturing compiler inputs; a funded lane proves its case mode when opened. */
export async function requireRepositoryCompilerCaseV1(workspace:string,control:ResourceLeaseControl,platform:string=process.platform,lane:(workspace:string)=>boolean=repositoryCompilerLanePresentV1):Promise<void>{
 checkResourceLeaseControl(control);if(platform!=="darwin"||lane(workspace))return;
 let directory=repositoryPartitionBaseDirectoryV1(workspace,"rust");const backend=nativeStorageBackendOfDirectoryV1(directory,{platform}).id;checkResourceLeaseControl(control);
 if(backend===substrate.definitions.Protocol.const.mountedBackend){const sensitive=await nativeImageMountedCaseSensitiveV1(join(directory,nativeDirectoryProtocolV1().root),control.signal);checkResourceLeaseControl(control);if(!sensitive)throw Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);return;}
 if(backend!==substrate.definitions.Protocol.const.directoryBackend)throw Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);
 for(;;){
  checkResourceLeaseControl(control);
  let entry;try{entry=await lstat(directory);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;const parent=dirname(directory);if(parent===directory)throw error;directory=parent;continue;}
  const physical=await realpath(directory),resolved=entry.isSymbolicLink()?await lstat(physical):entry;if(!resolved.isDirectory())throw Error("Compiler backing parent must be a directory");directory=physical;break;
 }
 checkResourceLeaseControl(control);const sensitive=probeNativeDirectoryCaseSensitivityV1(directory);checkResourceLeaseControl(control);
 if(!sensitive)throw Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);
}

/** 🧭️ Tells before any admitted work whether the compiler backing is usable on this host, instead of refusing inside the admitted scope: a refusal there is recorded as the first failure of the command and closes its process admission, so the native fallback could never run after it. Only the declared case refusal answers `false`. */
export async function repositoryCompilerCaseUsableV1(workspace:string,control:ResourceLeaseControl,platform:string=process.platform,lane:(workspace:string)=>boolean=repositoryCompilerLanePresentV1):Promise<boolean>{
 try{await requireRepositoryCompilerCaseV1(workspace,control,platform,lane);return true;}
 catch(error){if((error as Error)?.message===nativeDirectoryProtocolV1().refusals.caseInsensitive)return false;throw error;}
}
