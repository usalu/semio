import {ensureInfiniteFontPublicationV1} from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {requireNativeBuildSchedulerCompatibilityV1} from "@semio-tech/process/native-release";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {join} from "node:path";
import {BundleScript} from "@semio-tech/process/routing";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1} from "../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {rootDevHubRequestV1} from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️hub-request/🟦️.ts";
import {DEV_LOCAL_HUB_DEFAULT_URL,parseHubPort} from "@semio-tech/framework-os-dev/local-hub/execution";
import { validateAndPublishTrustedStdioGisCandidate } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1, withRetainedMaterializedTrustedCatalogBundleV1 } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import {assertRetainedHubPreview2SourceV1} from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-preview2/🟦️.ts";
import {trustedBootstrapPreflightDescriptorsV1,trustedBootstrapSelectPackages} from "../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import {LOCAL_ADMIN_CAPABILITY_FILE,withLocalSessionBrokerV1} from "../🔐️credential-issuance/🟦️.ts";
import {withBuiltLocalHubHostV1,withRetainedLocalHubSourceV1,stopLocalHubV1,waitForLocalHubExitV1,LOCAL_HUB_ADMINISTRATOR_PROFILE,LOCAL_HUB_ADMINISTRATOR_SUBJECT,LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES,LOCAL_HUB_DEVELOPMENT_PROFILES,startLocalHub,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS,waitForReadiness,type LocalHubHostV1,type LocalHubHostContextV1} from "../🏃️execution/🟦️.ts";

/** 🗄️ Retains the development Hub and its catalog, with a private host for an explicit package selection. */
export class DevLocalHubScript extends BundleScript {
 async run(segments:string[]):Promise<void>{
  const request=rootDevHubRequestV1(["dev","hub",...segments]);
  if(!request)throw Error("Usage: local-hub-owner [loopback-url] [--packages plugin,plugin,…] [--source-cut[=<digest>]]");
  const selection=trustedBootstrapSelectPackages(request.packages??LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES);
  const hubUrl=(request.url??DEV_LOCAL_HUB_DEFAULT_URL).replace(/\/+$/u,""),port=parseHubPort(hubUrl);
  if(!request.sourceCut){trustedBootstrapPreflightDescriptorsV1(this.repoRoot,selection);await ensureInfiniteFontPublicationV1(this.repoRoot,this.invocation,"release");}
  const phase=scriptCompilerAdmissionControlV1(this.invocation,"hub:development",0);
  const serveQualified=async(host:LocalHubHostV1,context:LocalHubHostContextV1,actualPhase:ResourceLeaseControl)=>{
   const profiles=[...LOCAL_HUB_DEVELOPMENT_PROFILES,LOCAL_HUB_ADMINISTRATOR_PROFILE],run=await startLocalHub(host,profiles,{port,credentialSignIn:true,adminToken:process.env.OS_HUB_ADMIN_TOKEN??"dev-local-hub-admin",adminSubjects:[LOCAL_HUB_ADMINISTRATOR_SUBJECT],capture:false});
   let stopWork:ReturnType<typeof stopLocalHubV1>|undefined;
   const stop=():void=>{if(!stopWork){stopWork=stopLocalHubV1(run,"graceful");void stopWork.catch(()=>{});}};
   process.once("SIGINT",stop);process.once("SIGTERM",stop);
   const failures:unknown[]=[];
   try{
    await waitForReadiness(run,false,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
    await withLocalSessionBrokerV1(run,profiles,2,LOCAL_HUB_ADMINISTRATOR_PROFILE.profileId,async broker=>{
     if(request.sourceCut)await withRetainedLocalHubSourceV1(host,actualPhase,async source=>{
      const profileId=LOCAL_HUB_DEVELOPMENT_PROFILES[0]?.profileId;
      if(!profileId||!broker.record.profiles.includes(profileId)||broker.record.hubOrigin!==hubUrl)throw Error("Exact private browser broker required");
      console.log("[dev-local-hub] retained session "+JSON.stringify({version:1,directory:context.dataRoot,runId:broker.record.runId,origin:broker.record.hubOrigin,profileId,sourceDigest:source.digest}));
     });
     console.log(`[dev-local-hub] ready at ${hubUrl}; admin capability in ${join(context.dataRoot,LOCAL_ADMIN_CAPABILITY_FILE)}`);
     await waitForLocalHubExitV1(run);
    });
   }catch(error){failures.push(error);}
   process.off("SIGINT",stop);process.off("SIGTERM",stop);
   if(stopWork)try{await stopWork;}catch(error){if(!failures.includes(error))failures.push(error);}
   if(failures.length===1)throw failures[0];if(failures.length)throw new AggregateError(failures,"Development Hub and broker settlement failed");
  };
  const serve=async(host:LocalHubHostV1,context:LocalHubHostContextV1)=>{
   if(request.sourceCut){
    await withRetainedMaterializedTrustedCatalogBundleV1(host,context.control,selection,(_receipt,_phase,publish)=>publish());
    return serveQualified(host,context,context.control);
   }
   return withMaterializedTrustedCatalogBundleV1(host,context.control,selection,async(receipt,actualPhase)=>{await validateAndPublishTrustedStdioGisCandidate(host,actualPhase,receipt);return serveQualified(host,context,actualPhase);});
  };
  if(request.sourceCutDigest&&process.env.SEMIO_RETAINED_HUB_CHILD!=="1"){
   const {withRetainedHubChildV1}=await import("./📸️child/🟦️.ts");
   return withRetainedHubChildV1(this.repoRoot,this.invocation,segments,request.sourceCutDigest);
  }
  if(request.sourceCut){
   const use=async(snapshotSourceRoot:string)=>{
    requireNativeBuildSchedulerCompatibilityV1({cwd:snapshotSourceRoot,originCwd:this.repoRoot,schedulerFromPreparedCut:true,environment:{...process.env,SEMIO_BUILD_MODE:"release"}});
    trustedBootstrapPreflightDescriptorsV1(snapshotSourceRoot,selection);
    await assertRetainedHubPreview2SourceV1(snapshotSourceRoot,phase);
    return withBuiltLocalHubHostV1(this.invocation,phase,serve,{snapshotSourceRoot});
   };
   if(request.sourceCutDigest){
    const root=join(checkoutSnapshotBaseV1(this.repoRoot),checkoutSnapshotIdV1(request.sourceCutDigest));
    return withExistingCheckoutSnapshotV1(this.repoRoot,root,phase.signal,snapshot=>{if(snapshot.digest!==request.sourceCutDigest)throw Error("Exact retained Hub digest required");return use(snapshot.root);});
   }
   if(process.env.SEMIO_RETAINED_HUB_CHILD==="1")throw Error("Retained Hub child requires an exact digest");
   const {withFreshRetainedHubChildV1,withRetainedHubChildV1}=await import("./📸️child/🟦️.ts");
   return withCheckoutSnapshotV1({workspace:this.repoRoot,signal:phase.signal,omitGeneratedOutputs:true},snapshot=>withFreshRetainedHubChildV1(segments,snapshot.digest,args=>withRetainedHubChildV1(this.repoRoot,this.invocation,args,snapshot.digest)));
  }
  return withBuiltLocalHubHostV1(this.invocation,phase,serve,{
   snapshotSources:true,...(!request.packages?{developmentState:true}:{})
  });
 }
}
