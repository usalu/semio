import {constants} from "node:fs";
import {chmod,cp,lstat,readdir,realpath,readlink,unlink} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {materializeDependencySourcesV1,type MaterializationSourceV1} from "../🔗️dependencies/📦️materialize/🟦️.ts";
import {requireIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {checkoutSnapshotProtocolV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {landBindDependenciesV1,landBindNestedDependenciesV1,type LandBindingMutationV1} from "../../../../🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import {requireBoundedWorkspaceBindingPathsV1,requirePinnedWorkspaceBindingsV1} from "../🔗️dependencies/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {playgroundOverlayProgressV1} from "./⏱️progress/🟦️.ts";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {generatedTypescriptLinkV1} from "./🔗️generated/🟦️.ts";
import {repositoryCachePartitionRelativePathV1,repositoryCachePartitionRootDataV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { refuseDevV1 } from "../../📖️texts/🟦️.ts";

/** 🪞️ Copies one checked cut and binds its workspace packages inside the caller-owned destination; the cut stays read-only while every overlay file is made owner-writable (executables stay executable) so recipes can write their declared generated outputs. */
export async function materializePlaygroundSourceOverlayV1(workspace:string,source:string,digest:string,output:string,control:ResourceLeaseControl,inventory?:LandBindingMutationV1[],sources?:readonly MaterializationSourceV1[],mode:"source"|"dedupe"|"full"="full"):Promise<Awaited<ReturnType<typeof materializeDependencySourcesV1>>|undefined>{
 requireIssuedResourceControlV1(control);checkResourceLeaseControl(control);
 const policy=schema.definitions.Policy.const,proof=await requireCheckoutSnapshotRootV1(source,workspace);
 if(proof.digest!==digest||resolve(source)===resolve(output))throw refuseDevV1("invalid","cut.exact-separate-playground-source-cut-required");
 if(!checkoutSnapshotProtocolV1().excludeRootEntries.includes(".cache"))throw refuseDevV1("invalid","cut.excluded-checkout-machine-state-required");
 const machineState=machinePathV1(resolve(source),".cache");
 let copied=0;
 const copyProgress=playgroundOverlayProgressV1(control,"playground:overlay-copy",policy.progressIntervalMilliseconds);
 await copyProgress("start");
 await cp(source,output,{recursive:true,dereference:false,verbatimSymlinks:true,force:false,errorOnExist:true,mode:constants.COPYFILE_FICLONE,filter:async(from,to)=>{
  checkResourceLeaseControl(control);if(resolve(from)===join(resolve(source),".cache")||resolve(from)===machineState)return false;if(to.length>policy.maximumPathCharacters)throw refuseDevV1("invalid","cut.playground-overlay-path-exceeds-256-characters",{detail:JSON.stringify({root:output.slice(0,1024),path:relative(output,to).slice(0,1024),length:to.length,maximum:policy.maximumPathCharacters})});
  if(++copied%policy.progressEvery===0){await copyProgress("progress");await control.yieldContinuation();}
  return true;
 }});
 await copyProgress("finish");
 const proofProgress=playgroundOverlayProgressV1(control,"playground:overlay-proof",policy.progressIntervalMilliseconds);
 await proofProgress("start");
 const checked=await verifyCheckoutSnapshotV1(output,{strictLinks:true,signal:control.signal,onProgress:async files=>{checkResourceLeaseControl(control);if(files%policy.progressEvery===0){await proofProgress("progress");await control.yieldContinuation();}}});
 if(!checked.ok||checked.digest!==digest||checked.extra.length)throw refuseDevV1("invalid","cut.playground-overlay-differs-from-its-source-cut");
 await proofProgress("finish");
 const root=await realpath(output),products=[join(workspace,repositoryCachePartitionRelativePathV1("products")),repositoryCachePartitionRootDataV1(workspace,"products")],walk=async(directory:string):Promise<void>=>{
  for(const entry of await readdir(directory,{withFileTypes:true})){
   checkResourceLeaseControl(control);const path=join(directory,entry.name);
   if(entry.name==="node_modules")continue;
   if(entry.isFile())await chmod(path,(await lstat(path)).mode&0o111?0o755:0o644);
   else if(entry.isDirectory())await walk(path);
   else if(entry.isSymbolicLink()){const raw=await readlink(path);if(generatedTypescriptLinkV1(root,path,raw,products)){await unlink(path);inventory?.push({kind:"removed",path:relative(root,path).split(sep).join("/")});continue;}const target=await realpath(path),part=relative(root,target);if(part===".."||part.startsWith(".."+sep)||isAbsolute(part))throw refuseDevV1("failed","cut.playground-source-link-escapes-the-overlay-82ebf8");}
  }
 };
 await walk(output);checkResourceLeaseControl(control);
 const materialized=sources===undefined?undefined:await materializeDependencySourcesV1(sources,workspace,output,join(dirname(output),"d"),()=>checkResourceLeaseControl(control),mode);
 requireBoundedWorkspaceBindingPathsV1(workspace,output,control.signal);landBindDependenciesV1(workspace,output,undefined,"",undefined,inventory,materialized?.relocations);landBindNestedDependenciesV1(workspace,output,undefined,undefined,undefined,inventory,materialized?.relocations);requirePinnedWorkspaceBindingsV1(workspace,output,materialized===undefined?undefined:join(dirname(output),"d"));checkResourceLeaseControl(control);return materialized;
}
