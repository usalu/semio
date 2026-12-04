import {bindCapturedPhysicalSourceV1,clearPinnedAuthorityV1,withImplementationPinV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {isClosedOwnerRegistryInvalidationV1,settleOwnerRegistryV1,withOwnerRegistryCustodyV1} from "../📥️load/🧭️registry-follow/🟦️.ts";
import {readBuildOwnerRegistryV1} from "../🚪️admission/🟦️.ts";
import {assertGraphGenerationFormatV1,generationHostV1,preflightGraphGenerationV1,readGraphImplementationRowsV1,sayGraphGenerationV1} from "../🕰️host/🟦️.ts";
import {implementationFactsV1,loadGenerationGraphV1,serveNativeCurrentCatalogueV1} from "../🕰️generations/🔌️load/🟨️.mjs";
import {requireBuildCatalogueNoticesV1} from "../📜️contract/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import type {CataloguePresentationV1,SealedCatalogueResultV1} from "../🔍️projection/📡️worker/🟦️.ts";

/** 🔖️ Retains source and registry authority for an admitted current-generation query. */
export function withCurrentBuildGraphV1<T>(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(host:ReturnType<typeof generationHostV1>)=>Promise<T>){
 const attempt=()=>{clearPinnedAuthorityV1();return withImplementationPinV1(async()=>{
  requireIssuedResourceControlInvocationV1(control,invocation);
  checkResourceLeaseControl(control);checkScriptInvocation(invocation);
  const registry=await profilePhaseV1("graph.current.registry",async()=>{
   const producer=await import("../📥️inference/📍️coordinates/📖️physical/🟨️.mjs");
   return readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root)));
  });
  const host=await profilePhaseV1("graph.current.host",()=>generationHostV1(root,invocation,control,registry));
  const value=await body(host);
  checkScriptInvocation(invocation);return value;
 });};
 return profilePhaseV1("graph.current.registry-follow",()=>settleOwnerRegistryV1(root,attempt,{aborted:()=>invocation.control.signal.aborted,say:line=>{process.stderr.write(line);}}));
}

/** 📇️ Projects one current catalogue while its generation is retained by the original store reader. */
export async function readCurrentBuildCatalogueV1(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl,subject:"projects"|"targets",presentation?:CataloguePresentationV1):Promise<SealedCatalogueResultV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkResourceLeaseControl(control);checkScriptInvocation(invocation);
 const {bindNativeCurrentCatalogueV1}=await import("../🔍️projection/👓️reader/🟦️.ts");
 const render=await bindNativeCurrentCatalogueV1(root,subject,invocation,control,presentation);
 if(render!==undefined){
  clearPinnedAuthorityV1();
  const native=await withImplementationPinV1(()=>serveNativeCurrentCatalogueV1({
   preflight:()=>preflightGraphGenerationV1(root),assertFormat:assertGraphGenerationFormatV1,
   async implementation(){
    if(bindCapturedPhysicalSourceV1(root)!==undefined){
     const facts=await profilePhaseV1("graph.current.implementation.capture",async()=>{
      try{
       const {readCapturedImplementationV1}=await import("../📥️inference/♻️revision/📋️roster/📌️capture/🟦️.ts");
       return await readCapturedImplementationV1(root,invocation);
      }catch{checkScriptInvocation(invocation);return undefined;}
     });
     if(facts!==undefined){profileMarkV1("graph.current.implementation.capture-served");return facts;}
    }
    return {mode:"retained",rows:implementationFactsV1(await readGraphImplementationRowsV1(root))};
   },signal:control.signal,say:sayGraphGenerationV1,
  },rows=>withOwnerRegistryCustodyV1<Awaited<ReturnType<typeof render>>>(control.signal,contain=>contain(async()=>{
   const result=await render(rows);
   if(result)requireBuildCatalogueNoticesV1(result.graph.unavailable);
   checkScriptInvocation(invocation);
   return result;
  })))).catch(error=>{if(!isClosedOwnerRegistryInvalidationV1(error))throw error;return undefined;});
  if(native!==undefined){checkScriptInvocation(invocation);return native;}
 }
 return withCurrentBuildGraphV1(root,invocation,control,async host=>{
 const {graph}=await loadGenerationGraphV1<SealedCatalogueResultV1>(host,{policy:"current",lean:true,async catalogue(listing,actual):Promise<SealedCatalogueResultV1>{
  const reader=actual as ResourceLeaseControl;
  const {nativeCatalogueNamesV1,nativeSealedBuildCatalogueV1}=await import("../🔍️projection/📡️worker/🟦️.ts");
  const sealed=listing.sealed&&await nativeSealedBuildCatalogueV1(root,subject,listing.sealed,invocation,reader,presentation);
  if(sealed){requireBuildCatalogueNoticesV1(sealed.unavailable);return sealed;}
  requireBuildCatalogueNoticesV1(listing.unavailable);
  const projects=listing.projects,native=await nativeCatalogueNamesV1(root,subject,projects,invocation,reader);
  const names=native??(subject==="projects"?projects.map(row=>row.name):[...new Set(projects.flatMap(row=>row.targets))]).sort();
  checkResourceLeaseControl(reader);checkScriptInvocation(invocation);
  return{names,unavailable:[...listing.unavailable]};
 }});
 return graph;
 });
}
