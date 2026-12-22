//! 🪪️ A ready receipt borrowed from the actual retained Host and live run.
import {trustedBootstrapCurrent} from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🔄️rotation-and-current-pointer/🟦️.ts";
import type {TrustedBootstrapPublishedV1} from "../../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import {requireLocalHubRunHostV1,waitForReadiness,withLocalHubRunTaskV1,withRetainedLocalHubSourceV1,type LocalHubHostV1,type LocalHubRun} from "../../🏃️execution/🟦️.ts";
import {readRetainedHubReadyReceiptV1,type RetainedHubReadyReceiptV1} from "./📋️data.ts";

/** 🔐️ Requires the exact publication issued by the retained producer. */
export function requireRetainedHubPublicationV1(dataRoot:string,expected:TrustedBootstrapPublishedV1,sourceDigest:string):TrustedBootstrapPublishedV1{
 const current=trustedBootstrapCurrent(dataRoot);
 if(!current||current.profileId!==expected.profileId||current.generationId!==expected.generationId||current.bundleSha256!==expected.bundleSha256||current.currentSha256!==expected.currentSha256||current.sourceCutDigest!==sourceDigest||expected.sourceCutDigest!==sourceDigest)throw Error("Exact retained Hub publication required");
 return current;
}

/** 🛂️ Borrows ready facts only inside the same live Host, Run and retained source authority. */
export function withReadyRetainedHubReceiptV1<T>(host:LocalHubHostV1,run:LocalHubRun,phase:ResourceLeaseControl,expected:TrustedBootstrapPublishedV1,consume:(receipt:RetainedHubReadyReceiptV1,control:ResourceLeaseControl,sourceRoot:string)=>Promise<T>):Promise<T> {
 if(typeof consume!=="function")throw Error("Actual ready receipt consumer required");
 requireLocalHubRunHostV1(host,run);
 return withRetainedLocalHubSourceV1(host,phase,source=>withLocalHubRunTaskV1(run,async(control,context)=>{
  requireLocalHubRunHostV1(host,run);checkResourceLeaseControl(control);
  await waitForReadiness(run);requireLocalHubRunHostV1(host,run);checkResourceLeaseControl(control);
  requireRetainedHubPublicationV1(context.dataRoot,expected,source.digest);
  const receipt=readRetainedHubReadyReceiptV1({version:1,pid:run.child.pid,runId:run.runId,sourceDigest:source.digest,origin:`http://127.0.0.1:${run.port}`,binaryPath:context.binaryPath,dataRoot:context.dataRoot});
  return consume(receipt,control,source.root);
 }));
}
