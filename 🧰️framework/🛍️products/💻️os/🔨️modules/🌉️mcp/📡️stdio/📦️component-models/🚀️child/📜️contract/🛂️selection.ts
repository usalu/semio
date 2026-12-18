import {lstat,realpath} from "node:fs/promises";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";
import {readPhysicalFileV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {generatedCargoComponentModelArgumentsV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🧬️generated/🟨️.mjs";
import {requireHeldMcpCheckoutV1,type HeldMcpCheckoutV1} from "../../../🏗️staging/mcp-checkout.ts";
import {inspectMcpPublisherV1,type ObservedMcpPublisherV1} from "../../🛡️publisher/🟦️.ts";
import {mcpComponentModelTargetV1,parseMcpModelRequestV1} from "./🟦️.ts";

/** 🛂️ Resolves one observed publisher in a held cut; the result grants no child execution authority. */
export async function resolveHeldMcpModelRequestV1(handle:HeldMcpCheckoutV1,invocation:ScriptInvocation,control:ResourceLeaseControl,catalogRoot:string,missing:Readonly<{pluginId:string;cratePath:string}>,expected?:ObservedMcpPublisherV1) {
 const cut=requireHeldMcpCheckoutV1(handle,invocation,control),local=relative(cut.sourceRoot,catalogRoot);
 if(!local||isAbsolute(local)||local===".."||local.startsWith(".."+sep)||resolve(catalogRoot)!==catalogRoot)throw Error("Cut-local catalog required");
 const publisher=await inspectMcpPublisherV1(cut.sourceRoot,catalogRoot,missing,control.signal,expected);
 const manifestPath=publisher.cratePath+"/Cargo.toml",path=join(cut.sourceRoot,manifestPath);
 if(await realpath(path)!==path)throw Error("Canonical held component manifest required");
 const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>1048576n)throw Error("Bounded physical component manifest required");
 const {bytes}=await readPhysicalFileV1(path,{maxBytes:1048576,maxWork:18,chunkBytes:65536,cancelled:()=>control.signal.aborted,remainingMs:()=>Number.MAX_SAFE_INTEGER,onProgress:()=>{}});
 const after=await lstat(path,{bigint:true});if(!after.isFile()||[after.dev,after.ino,after.size,after.mtimeNs,after.ctimeNs].some((value,index)=>value!==[before.dev,before.ino,before.size,before.mtimeNs,before.ctimeNs][index]))throw Error("Component manifest changed while reading");
 const manifest=runtimeParseTomlV1(new TextDecoder("utf-8",{fatal:true}).decode(bytes)) as {package?:{name?:unknown;metadata?:{component?:{package?:unknown};semio?:{"component-kind"?:unknown}}}};
 if(manifest.package?.name!==publisher.packageName||manifest.package?.metadata?.component?.package!==publisher.packageId||manifest.package?.metadata?.semio?.["component-kind"]!==publisher.role)throw Error("Manifest differs from observed publisher");
 const args=generatedCargoComponentModelArgumentsV1(manifest,manifestPath);if(!args)throw Error("Declared component model target required");
 await inspectMcpPublisherV1(cut.sourceRoot,catalogRoot,missing,control.signal,publisher);
 requireHeldMcpCheckoutV1(handle,invocation,control);
 const request=parseMcpModelRequestV1({version:1,sourceDigest:cut.sourceDigest,catalogDigest:publisher.digest,pluginId:publisher.pluginId,cratePath:publisher.cratePath,packageName:publisher.packageName,mode:cut.mode,target:mcpComponentModelTargetV1(publisher.packageName,cut.mode)});
 return Object.freeze({request,args,catalog:publisher});
}
