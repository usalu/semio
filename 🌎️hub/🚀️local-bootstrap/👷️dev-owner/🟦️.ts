import type {TrustedBootstrapPublishedV1} from "../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import {ensureInfiniteFontPublicationV1} from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {requireNativeBuildSchedulerCompatibilityV1} from "@semio-tech/process/native-release";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {validateJsonSchemaSubset} from "../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import sessionSchema from "./session.schema.json" with {type:"json"};
import {seedDevHubTestPeopleV1} from "./🧑️test-people/🟦️.ts";
import {trustedBootstrapCurrent} from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🔄️rotation-and-current-pointer/🟦️.ts";
import {join} from "node:path";
import {BundleScript} from "@semio-tech/process/routing";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1} from "../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {rootDevHubRequestV1} from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️hub-request/🟦️.ts";
import {DEV_LOCAL_HUB_DEFAULT_URL,parseHubPort} from "@semio-tech/framework-os-dev/local-hub/execution";
import { validateAndPublishTrustedCandidate } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1, withRetainedMaterializedTrustedCatalogBundleV1 } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import {assertRetainedHubPreview2SourceV1} from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-preview2/🟦️.ts";
import {trustedBootstrapPreflightDescriptorsV1,trustedBootstrapSelectPackages,trustedBootstrapProfileIdV1} from "../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import {LOCAL_ADMIN_CAPABILITY_FILE,withLocalSessionBrokerV1} from "../🔐️credential-issuance/🟦️.ts";
import {requireRetainedHubPublicationV1,withReadyRetainedHubReceiptV1} from "./🪪️ready/🟦️.ts";
import {RETAINED_HUB_READY_PREFIX_V1} from "./🪪️ready/📋️data.ts";
import {withBuiltLocalHubHostV1,withRetainedLocalHubSourceV1,stopLocalHubV1,waitForLocalHubExitV1,LOCAL_HUB_ADMINISTRATOR_PROFILE,LOCAL_HUB_ADMINISTRATOR_SUBJECT,LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES,LOCAL_HUB_DEVELOPMENT_PROFILES,startLocalHub,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS,waitForReadiness,finishLocalHub,type LocalHubRun,type LocalHubHostV1,type LocalHubHostContextV1} from "../🏃️execution/🟦️.ts";

export type RetainedDevHubSessionV1=Readonly<{version:1;directory:string;runId:string;origin:string;profileId:string;sourceDigest:string;capabilityPath:string;publication:Readonly<{profileId:string;generation:string;bundleSha256:string;pointerSha256:string}>;catalogProfileId:string;sourceRoot:string}>;

/** 🔐️ Holds the broker, source, live run and exact publication across the consumer. */
export function withRetainedDevHubSessionV1<T>(host:LocalHubHostV1,run:LocalHubRun,phase:ResourceLeaseControl,origin:string,catalogProfileId:string,expected:TrustedBootstrapPublishedV1,consume:(session:RetainedDevHubSessionV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const profiles=[...LOCAL_HUB_DEVELOPMENT_PROFILES,LOCAL_HUB_ADMINISTRATOR_PROFILE];
 return withLocalSessionBrokerV1(run,profiles,2,LOCAL_HUB_ADMINISTRATOR_PROFILE.profileId,broker=>withReadyRetainedHubReceiptV1(host,run,phase,expected,async(receipt,control,sourceRoot)=>{
  const profileId=LOCAL_HUB_DEVELOPMENT_PROFILES[0]?.profileId;
  if(!profileId||!broker.record.profiles.includes(profileId)||broker.record.runId!==receipt.runId||broker.record.hubOrigin!==origin||receipt.origin!==origin)throw Error("Exact retained Hub broker and readiness receipt required");
  const current=requireRetainedHubPublicationV1(receipt.dataRoot,expected,receipt.sourceDigest);
  if(current.profileId!==catalogProfileId)throw Error("Exact retained Hub publication required");
  const publication={profileId:current.profileId,generation:current.generationId,bundleSha256:current.bundleSha256,pointerSha256:current.currentSha256};
  const session:RetainedDevHubSessionV1={version:1,directory:receipt.dataRoot,runId:receipt.runId,origin,profileId,sourceDigest:receipt.sourceDigest,capabilityPath:join(receipt.dataRoot,LOCAL_ADMIN_CAPABILITY_FILE),publication,catalogProfileId,sourceRoot};
  if(validateJsonSchemaSubset(sessionSchema,session).length)throw Error("Invalid retained Hub session");
  checkResourceLeaseControl(control);const result=await consume(session,control);checkResourceLeaseControl(control);
  const after=trustedBootstrapCurrent(receipt.dataRoot);if(!after||after.profileId!==current.profileId||after.sourceCutDigest!==current.sourceCutDigest||after.generationId!==current.generationId||after.bundleSha256!==current.bundleSha256||after.currentSha256!==current.currentSha256)throw Error("Retained Hub publication changed");
  return result;
 }));
}

/** 🛑️ Settles the owned child after the scoped consumer and preserves all failures. */
async function settleDevLocalHubV1<T>(run:LocalHubRun,body:()=>Promise<T>,stop:()=>void,pending:()=>Promise<unknown>|undefined):Promise<T>{
 let result:T|undefined;const failures:unknown[]=[];try{result=await body();}catch(error){failures.push(error);}
 try{if(run.child.exitCode===null&&run.child.signalCode===null)stop();await pending();}catch(error){if(!failures.includes(error))failures.push(error);}
 try{await finishLocalHub(run);}catch(error){if(!failures.includes(error))failures.push(error);}
 if(failures.length===1)throw failures[0];if(failures.length)throw new AggregateError(failures,"Development Hub settlement failed");return result as T;
}

/** 🗄️ Retains the development Hub and its catalog, with a private host for an explicit package selection. */
export class DevLocalHubScript extends BundleScript {
 async run(segments:string[]):Promise<void>{await this.execute(segments);}
 async withRetainedSession<T>(segments:string[],consume:(session:RetainedDevHubSessionV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
  if(typeof consume!=="function")throw Error("Actual retained Hub session consumer required");
  const request=rootDevHubRequestV1(["dev","hub",...segments]);if(process.env.SEMIO_RETAINED_HUB_CHILD!=="1"||!request?.sourceCutDigest)throw Error("An exact retained Hub child is required");
  return this.execute(segments,(session,control)=>consume(session,control)) as Promise<T>;
 }
 private async execute<T>(segments:string[],consume?:(session:RetainedDevHubSessionV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T|void>{
  const request=rootDevHubRequestV1(["dev","hub",...segments]);
  if(!request)throw Error("Usage: local-hub-owner [loopback-url] [--packages plugin,plugin,…] [--test-people] [--source-cut[=<digest>]]");
  const selection=trustedBootstrapSelectPackages(request.packages??LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES);
  const hubUrl=(request.url??DEV_LOCAL_HUB_DEFAULT_URL).replace(/\/+$/u,""),port=parseHubPort(hubUrl);
  if(!request.sourceCut){trustedBootstrapPreflightDescriptorsV1(this.repoRoot,selection);await ensureInfiniteFontPublicationV1(this.repoRoot,this.invocation,"release");}
  const phase=scriptCompilerAdmissionControlV1(this.invocation,"hub:development",0);
  const serveQualified=async(host:LocalHubHostV1,context:LocalHubHostContextV1,actualPhase:ResourceLeaseControl,expected?:TrustedBootstrapPublishedV1)=>{
   if(request.testPeople)seedDevHubTestPeopleV1({origin:hubUrl,binaryPath:context.binaryPath,dataRoot:context.dataRoot,environment:context.environment},line=>console.log(line));
   const profiles=[...LOCAL_HUB_DEVELOPMENT_PROFILES,LOCAL_HUB_ADMINISTRATOR_PROFILE],run=await startLocalHub(host,profiles,{port,credentialSignIn:true,adminToken:process.env.OS_HUB_ADMIN_TOKEN??"dev-local-hub-admin",adminSubjects:[LOCAL_HUB_ADMINISTRATOR_SUBJECT],capture:false});
   let stopWork:ReturnType<typeof stopLocalHubV1>|undefined;
   const stop=():void=>{if(!stopWork){stopWork=stopLocalHubV1(run,"graceful");void stopWork.catch(()=>{});}};
   process.once("SIGINT",stop);process.once("SIGTERM",stop);
   if(consume){if(!expected)throw Error("Exact retained publication evidence required");try{return await settleDevLocalHubV1(run,async()=>{await waitForReadiness(run,false,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);return withRetainedDevHubSessionV1(host,run,actualPhase,hubUrl,trustedBootstrapProfileIdV1(selection),expected,consume);},stop,()=>stopWork);}finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}}
   const failures:unknown[]=[];
   try{
    await waitForReadiness(run,false,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
    await withLocalSessionBrokerV1(run,profiles,2,LOCAL_HUB_ADMINISTRATOR_PROFILE.profileId,async broker=>{
     if(request.sourceCut){if(!expected)throw Error("Exact retained publication evidence required");await withRetainedLocalHubSourceV1(host,actualPhase,async source=>{
      const profileId=LOCAL_HUB_DEVELOPMENT_PROFILES[0]?.profileId;
      if(!profileId||!broker.record.profiles.includes(profileId)||broker.record.hubOrigin!==hubUrl)throw Error("Exact private browser broker required");
      console.log("[dev-local-hub] retained session "+JSON.stringify({version:1,directory:context.dataRoot,runId:broker.record.runId,origin:broker.record.hubOrigin,profileId,sourceDigest:source.digest}));
      await withReadyRetainedHubReceiptV1(host,run,actualPhase,expected,async receipt=>{
       if(receipt.runId!==broker.record.runId||receipt.sourceDigest!==source.digest||receipt.origin!==broker.record.hubOrigin||receipt.dataRoot!==context.dataRoot||receipt.binaryPath!==context.binaryPath)throw Error("Exact retained Hub broker and readiness receipt required");
       console.log(RETAINED_HUB_READY_PREFIX_V1+JSON.stringify(receipt));
      });
     });}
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
    const published=await withRetainedMaterializedTrustedCatalogBundleV1(host,context.control,selection,(_receipt,_phase,publish)=>publish());
    return serveQualified(host,context,context.control,published);
   }
   return withMaterializedTrustedCatalogBundleV1(host,context.control,selection,async(receipt,actualPhase)=>{await validateAndPublishTrustedCandidate(host,actualPhase,receipt);return serveQualified(host,context,actualPhase);});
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
    const id=checkoutSnapshotIdV1(request.sourceCutDigest),root=join(checkoutSnapshotBaseV1(this.repoRoot),id);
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
