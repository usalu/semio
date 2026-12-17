import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {join,dirname} from "node:path";
import {withBuiltLocalHubHostV1,withLocalHubHostTaskV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {LocalHubHostLedgerV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/🎛️host/🟦️.ts";
import {collabScopesV1,finishCollabDevServerV1,type CollabScopeV1} from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🧭️scope-and-dev-servers/🟦️.ts";
import {withMaterializedTrustedCatalogBundleV1} from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import {validateAndPublishTrustedStdioGisCandidate} from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import {trustedBootstrapSelectPackages,trustedBootstrapPreflightSelectionV1,trustedBootstrapPreflightDescriptorsV1} from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import {assertRasterCatalogCandidate} from "./raster-catalog-candidate.ts";

export function rasterCollabCatalogSelection(){return trustedBootstrapSelectPackages("stdio,gis,raster,space");}

export function withRasterCollabHost<T>(invocation:ScriptInvocation,control:CompilerAdmissionControl,capturePath:string,run:(scope:CollabScopeV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const selection=rasterCollabCatalogSelection();
 const workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot;
 trustedBootstrapPreflightSelectionV1(workspace,selection);
 trustedBootstrapPreflightDescriptorsV1(workspace,selection);
 return withBuiltLocalHubHostV1(invocation,control,(host,context)=>
  withMaterializedTrustedCatalogBundleV1(host,context.control,selection,async(receipt,phase)=>{
   const staged=join(dirname(receipt.bundlePath),"packages","raster","component.wasm");
   await assertRasterCatalogCandidate(capturePath,staged);
   await validateAndPublishTrustedStdioGisCandidate(host,phase,receipt);
   return withLocalHubHostTaskV1(host,phase,async actual=>{
    const scope:CollabScopeV1={host,context:actual,servers:new Set(),ledger:new LocalHubHostLedgerV1(),live:true,serverBirths:0};
    return collabScopesV1.run(scope,async()=>{
     let output:T|undefined;const failures:unknown[]=[];
     try{output=await run(scope);}catch(error){failures.push(error);}
     scope.live=false;scope.ledger.stop();
     try{await scope.ledger.drain();}catch(error){if(!failures.includes(error))failures.push(error);}
     scope.ledger.close();
     for(const server of scope.servers)try{await finishCollabDevServerV1(server);}catch(error){if(!failures.includes(error))failures.push(error);}
     if(failures.length===1)throw failures[0];
     if(failures.length)throw new AggregateError(failures,"Raster collaboration owned-host cleanup failed");
     return output as T;
    });
   });
  })
 );
}
