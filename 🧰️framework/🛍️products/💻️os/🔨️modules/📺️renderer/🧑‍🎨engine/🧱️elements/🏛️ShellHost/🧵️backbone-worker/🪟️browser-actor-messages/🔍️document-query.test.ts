import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { BrowserDocumentQueryMailbox, type BrowserDocumentQueryResult } from "@semio-tech/framework/browser-bundle/document-query";
import { settleBrowserActorDocumentQueryV1 } from "./🔍️document-query.ts";
import fixture from "./🔍️document-query.json";

const owner={spaceId:"space",documentId:"document",clientInstanceId:"client",verifiedSurfaceId:"surface",activationGeneration:"1",surfaceKey:"editor",surfaceRevision:5};
const result:BrowserDocumentQueryResult={kind:"browser-actor-document-query-result",owner,sequence:1,outcome:"answered",answer:"receipt"};
test("settles document queries only for the current mounted actor",async()=>{
 const oracle=new Database(":memory:");
 const admitted=oracle.query("select (?1=?2 and ?2=?3 and ?4=?5 and ?6=?7 and ?8=?9 and ?10=1) as pass");
 try{
  for(const vector of fixture){
   const controller=new AbortController(),workerCurrent=vector.workerCurrent!==false;
   const mailbox=new BrowserDocumentQueryMailbox(()=>{});
   const pending=mailbox.query(owner,"example","{}",controller.signal);
   const entry=vector.entry==="missing"?undefined:{clientInstanceId:vector.entry==="foreign"?"foreign":"client",session:{instanceId:7}};
   const retained=vector.retained==="missing"?undefined:{clientInstanceId:"client",sessionInstanceId:vector.retained==="replacement"?8:7,verifiedSurfaceId:vector.retained==="surface"?"other":"surface",activationGeneration:vector.retained==="generation"?"2":"1",queries:mailbox};
   const row=admitted.get(result.owner.clientInstanceId,entry?.clientInstanceId??null,retained?.clientInstanceId??null,entry?.session.instanceId??null,retained?.sessionInstanceId??null,result.owner.verifiedSurfaceId,retained?.verifiedSurfaceId??null,result.owner.activationGeneration,retained?.activationGeneration??null,Number(workerCurrent)) as {pass:number|null};
   try{
    expect(Boolean(row.pass),vector.id).toBe(vector.expected);
    expect(settleBrowserActorDocumentQueryV1(result,workerCurrent,entry,retained),vector.id).toBe(vector.expected);
   }finally{controller.abort();}
   expect(await pending,vector.id).toEqual(vector.expected?result:undefined);
  }
 }finally{oracle.close();}
});
