import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {join} from "node:path";
import {BundleScript} from "@semio-tech/process/routing";
import { withRepositoryDevelopmentStateV1 } from "@semio-tech/repo-lib/storage";
import {DEV_LOCAL_HUB_DEFAULT_URL,parseHubPort} from "@semio-tech/framework-os-dev/local-hub/execution";
import { validateAndPublishTrustedStdioGisCandidate } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1 } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import {trustedBootstrapSelectPackages} from "../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import {LOCAL_ADMIN_CAPABILITY_FILE,withLocalSessionBrokerV1} from "../🔐️credential-issuance/🟦️.ts";
import {withBuiltLocalHubHostV1,withPublishedDevelopmentLocalHubHostV1,stopLocalHubV1,waitForLocalHubExitV1,LOCAL_HUB_ADMINISTRATOR_PROFILE,LOCAL_HUB_ADMINISTRATOR_SUBJECT,LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES,LOCAL_HUB_DEVELOPMENT_PROFILES,startLocalHub,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS,waitForReadiness,type LocalHubHostV1,type LocalHubHostContextV1} from "../🏃️execution/🟦️.ts";

/** 🗄️ Retains the development Hub and its catalog, with a private host for an explicit package selection. */
export class DevLocalHubScript extends BundleScript {
 async run(segments:string[]):Promise<void>{
  const packageFlag=segments.indexOf("--packages");
  const packaged=packageFlag>=0;
  const [hubArg,...extra]=packaged?segments.slice(0,packageFlag):segments;
  const packages=packaged?segments[packageFlag+1]:LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES;
  if(extra.length||!packages||(packaged&&segments.length!==packageFlag+2))throw Error("Usage: local-hub-owner [loopback-url] [--packages plugin,plugin,…]");
  const selection=trustedBootstrapSelectPackages(packages);
  const hubUrl=(hubArg??DEV_LOCAL_HUB_DEFAULT_URL).replace(/\/+$/u,""),port=parseHubPort(hubUrl),phase=scriptCompilerAdmissionControlV1(this.invocation,"hub:development",0);
  const serve=(host:LocalHubHostV1,context:LocalHubHostContextV1)=>withMaterializedTrustedCatalogBundleV1(host,context.control,selection,async(receipt,actualPhase)=>{
   await validateAndPublishTrustedStdioGisCandidate(host,actualPhase,receipt);
   const profiles=[...LOCAL_HUB_DEVELOPMENT_PROFILES,LOCAL_HUB_ADMINISTRATOR_PROFILE],run=await startLocalHub(host,profiles,{port,credentialSignIn:true,adminToken:process.env.OS_HUB_ADMIN_TOKEN??"dev-local-hub-admin",adminSubjects:[LOCAL_HUB_ADMINISTRATOR_SUBJECT],capture:false});
   let stopWork:ReturnType<typeof stopLocalHubV1>|undefined;
   const stop=():void=>{if(!stopWork){stopWork=stopLocalHubV1(run,"graceful");void stopWork.catch(()=>{});}};
   process.once("SIGINT",stop);process.once("SIGTERM",stop);
   const failures:unknown[]=[];
   try{await waitForReadiness(run,false,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);await withLocalSessionBrokerV1(run,profiles,2,LOCAL_HUB_ADMINISTRATOR_PROFILE.profileId,async()=>{console.log(`[dev-local-hub] ready at ${hubUrl}; admin capability in ${join(context.dataRoot,LOCAL_ADMIN_CAPABILITY_FILE)}`);await waitForLocalHubExitV1(run);});}catch(error){failures.push(error);}
   process.off("SIGINT",stop);process.off("SIGTERM",stop);
   if(stopWork)try{await stopWork;}catch(error){if(!failures.includes(error))failures.push(error);}
   if(failures.length===1)throw failures[0];if(failures.length)throw new AggregateError(failures,"Development Hub and broker settlement failed");
  });
  return packaged
   ? withBuiltLocalHubHostV1(this.invocation,phase,serve)
   : withRepositoryDevelopmentStateV1(this.invocation,phase,(state,statePhase)=>withPublishedDevelopmentLocalHubHostV1(this.invocation,statePhase,state,serve));
 }
}
