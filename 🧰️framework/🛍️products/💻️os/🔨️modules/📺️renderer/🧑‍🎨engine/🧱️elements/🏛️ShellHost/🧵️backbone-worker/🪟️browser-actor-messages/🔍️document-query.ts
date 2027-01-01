import type { BrowserDocumentQueryMailbox, BrowserDocumentQueryResult } from "@semio-tech/framework/browser-bundle/document-query";

type OpenActor = Readonly<{ clientInstanceId?:string; session:Readonly<{instanceId:number}> }>;
type RetainedActor = Readonly<{
  clientInstanceId:string;
  sessionInstanceId:number;
  verifiedSurfaceId:string;
  activationGeneration:string;
  queries:Pick<BrowserDocumentQueryMailbox,"settle">;
}>;

/** 🔍️ Settles the exact query only while the sending worker and mounted actor still own it. */
export function settleBrowserActorDocumentQueryV1(
  result:BrowserDocumentQueryResult,workerCurrent:boolean,entry:OpenActor|undefined,retained:RetainedActor|undefined,
):boolean{
  const owner=result.owner;
  return workerCurrent&&entry!==undefined&&retained!==undefined
    &&entry.clientInstanceId===owner.clientInstanceId&&retained.clientInstanceId===owner.clientInstanceId
    &&retained.sessionInstanceId===entry.session.instanceId&&retained.verifiedSurfaceId===owner.verifiedSurfaceId
    &&retained.activationGeneration===owner.activationGeneration&&retained.queries.settle(result);
}
