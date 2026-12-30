import {afterEach,expect,test} from "bun:test";
import {IndexedDbDouble} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import {durableOutboxBound} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import {artifacts,setWorkerPostTestSink} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import {newArtifactState,handleLocalMsg} from "./🗑️generated/outbox-generation/lifecycle-run.ts";
import {restoreFolderOutbox} from "./🗑️generated/outbox-generation/restore-run.ts";
import fixture from "./outbox-worker-admission.fixture.json";

const previous=globalThis.indexedDB,db=new IndexedDbDouble();globalThis.indexedDB=db.factory;
const domain={id:"operation-1",actor:"local",document:fixture.documentId,schemaVersion:"fixture.schema",deps:[],payloadHash:"0",diff:{schemaId:"fixture.schema",payload:{id:"operation-1"}},inverse:{targetOperation:"operation-1",inverseDiff:{schemaId:"fixture.schema",payload:null},baseVersion:0,dependencies:[],undoPolicy:"exactBaseOnly"}};
function stateFor(key:string){const state=newArtifactState({documentId:fixture.documentId,schema:"fixture.schema",actor:"local",bindings:[{kind:"browser",dataClass:"persistedLocalOnly",key,epoch:1}],watchExternal:false} as never,key,{postMessage:()=>{},close:()=>{}} as never,"client");state.folderBootstrapped=true;artifacts.set(key,state);return state;}
afterEach(()=>{setWorkerPostTestSink(null);artifacts.clear();});
test("same-tick edit is refused until generation capture completes, then ready writes can proceed",async()=>{
 const events:unknown[]=[];setWorkerPostTestSink(value=>events.push(value));const state=stateFor("early-entry");
 const opening=restoreFolderOutbox(state);await handleLocalMsg(state,{kind:"localMutations",envelopes:[domain]} as never);
 const rejection=events.map((value:any)=>value?.event).find((event:any)=>event?.kind==="commandOutcome");
 expect(rejection?.outcome?.code).toBe("local.outbox-not-ready");expect(state.pendingMutations).toHaveLength(0);
 await opening;const writer=durableOutboxBound(state)!;expect(await writer.admissionReady()).toBe(true);
 expect(state.status.writeFailure?.code).toBe("edit-not-stored");
 await handleLocalMsg(state,{kind:"localMutations",envelopes:[{...domain,id:"after-ready"}]} as never);await writer.settled();
 expect(state.pendingMutations).toHaveLength(1);state.docAbort.abort();await writer.close();
});
test("closing during asynchronous capture never publishes the writer",async()=>{
 const state=stateFor("cancel-entry"),opening=restoreFolderOutbox(state);state.closed=true;state.docAbort.abort();await opening;
 expect(durableOutboxBound(state)).toBeUndefined();expect(state.pendingMutations).toHaveLength(0);
});
afterEach(()=>{globalThis.indexedDB=db.factory;});
process.on("beforeExit",()=>{globalThis.indexedDB=previous;});
