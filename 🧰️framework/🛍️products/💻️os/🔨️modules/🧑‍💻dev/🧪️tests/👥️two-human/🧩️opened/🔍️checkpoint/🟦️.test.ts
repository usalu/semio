import { expect, test } from "bun:test";
import Ajv from "ajv";
import { BrowserDocumentQueryMailbox, type BrowserDocumentQueryRequest } from "@semio-tech/framework/browser-bundle/document-query";
import schema from "./observation.schema.json";
import cases from "./cases.json";
import { observeConvergedCheckpointsV1 } from "./🟦️.ts";

const evidence = { spaceId:"space", documentId:"document", checkpointId:"a".repeat(64), descriptorDigestV1:"b".repeat(64), head:4, aggregateSha256:"c".repeat(64) };
const owner = (clientInstanceId:string) => ({spaceId:"space",documentId:"document",clientInstanceId,verifiedSurfaceId:"surface",activationGeneration:"1",surfaceKey:"editor",surfaceRevision:2});

test("binds two real query mailboxes to closed scoped evidence", async () => {
  const valid = new Ajv().compile(schema);
  for (const row of cases) {
    const changed = row.change === "scope" ? {...evidence,documentId:"other"} : row.change === "checkpoint" ? {...evidence,checkpointId:"d".repeat(64)} : row.change === "head" ? {...evidence,head:5} : row.change === "extra" ? {...evidence,bearer:"secret"} : evidence;
    expect(valid(changed)).toBe(row.change !== "extra");
    const a = {owner:owner("a"),actor:{},session:{},current:()=>true,mailbox:undefined as unknown as BrowserDocumentQueryMailbox};
    const b = {owner:owner(row.change === "client" ? "a" : "b"),actor:row.change === "actor" ? a.actor : {},session:row.change === "session" ? a.session : {},current:()=>row.change !== "retired",mailbox:undefined as unknown as BrowserDocumentQueryMailbox};
    const create = (value:unknown) => {
      let mailbox:BrowserDocumentQueryMailbox;
      mailbox = new BrowserDocumentQueryMailbox(request => {
        if(request.kind !== "browser-actor-document-query") return;
        expect(request.capability).toBe("semio.document.checkpoint-observe.v1");
        expect(request.payload).toBe("{}");
        queueMicrotask(()=>mailbox.settle({kind:"browser-actor-document-query-result",owner:request.owner,sequence:request.sequence,outcome:"answered",answer:JSON.stringify(value)}));
      });
      return mailbox;
    };
    a.mailbox=create(evidence); b.mailbox=create(changed);
    const promise=observeConvergedCheckpointsV1({spaceId:"space",documentId:"document"},a,b,new AbortController().signal);
    if(row.accept) expect(await promise).toEqual({a:evidence,b:evidence});
    else await expect(promise).rejects.toThrow();
    a.mailbox.close();b.mailbox.close();
  }
});

test("retirement before reply refuses evidence and cancels its sibling", async () => {
  let live=true, cancelled=false, first!:BrowserDocumentQueryRequest;
  const aMailbox=new BrowserDocumentQueryMailbox(request=>{if(request.kind==="browser-actor-document-query")first=request;});
  const bMailbox=new BrowserDocumentQueryMailbox(request=>{if(request.kind==="browser-actor-document-query-cancel")cancelled=true;});
  const a={owner:owner("a"),actor:{},session:{},mailbox:aMailbox,current:()=>live};
  const b={owner:owner("b"),actor:{},session:{},mailbox:bMailbox,current:()=>true};
  const pending=observeConvergedCheckpointsV1({spaceId:"space",documentId:"document"},a,b,new AbortController().signal);
  live=false;
  aMailbox.settle({kind:"browser-actor-document-query-result",owner:first.owner,sequence:first.sequence,outcome:"answered",answer:JSON.stringify(evidence)});
  await expect(pending).rejects.toThrow();
  expect(cancelled).toBe(true);
  aMailbox.close();bMailbox.close();
});

test("owner identity replacement and caller scope mutation cannot redirect evidence", async () => {
  for (const change of ["actor","session","mailbox","scope"]) {
    const scope={spaceId:"space",documentId:"document"};
    const requests: {mailbox:BrowserDocumentQueryMailbox;request:BrowserDocumentQueryRequest}[]=[];
    const create=()=>{let mailbox:BrowserDocumentQueryMailbox;mailbox=new BrowserDocumentQueryMailbox(request=>{if(request.kind==="browser-actor-document-query")requests.push({mailbox,request});});return mailbox;};
    const a={owner:owner("a"),actor:{},session:{},mailbox:create(),current:()=>true};
    const b={owner:owner("b"),actor:{},session:{},mailbox:create(),current:()=>true};
    const pending=observeConvergedCheckpointsV1(scope,a,b,new AbortController().signal);
    if(change==="actor") a.actor={};
    if(change==="session") a.session={};
    if(change==="mailbox") a.mailbox=create();
    if(change==="scope") scope.documentId="other";
    for(const {mailbox,request} of requests) mailbox.settle({kind:"browser-actor-document-query-result",owner:request.owner,sequence:request.sequence,outcome:"answered",answer:JSON.stringify(change==="scope"?{...evidence,documentId:"other"}:evidence)});
    await expect(pending).rejects.toThrow();
    a.mailbox.close();b.mailbox.close();
  }
});
