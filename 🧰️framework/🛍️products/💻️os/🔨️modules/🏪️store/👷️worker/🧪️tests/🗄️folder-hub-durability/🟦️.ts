/** 🗄️ LAW: on a hub document with a folder, an edit the folder acknowledged while the hub is unreachable stays pending, unsaved and in the durable outbox, so a page killed now resends it; only the hub releases it. */
import { expect, test } from "bun:test";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { encodeDocumentArchiveBytes, type PersistenceBinding } from "../../../../../🟦️.ts";
import { saveFailureTextV1 } from "../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { listenToPeers } from "../../🚪️artifact-open/🟦️.ts";
import { captureFolderCoverage, discardUnsavedEdits, folderWorkUnacknowledged, persistFolderArchive, settleFolderArchive, takeFolderCoverage } from "../../📁️folder/✍️write/🟦️.ts";
import { settleCommittedEnvelopes } from "../../🧮️hub-ack/🟦️.ts";
import { bindDurableOutbox, queueOutbox } from "../../📮️hub-outbox/🟦️.ts";
import { createTsCloseEndpointV1 } from "../../🛑️close-preparation/🟦️.ts";

const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/folder-hub-durability" } as const;
const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://127.0.0.1:1", spaceId: "space" } as unknown as PersistenceBinding;

const archive = (name: string) => encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode(name), parent_spr: [], members: [] });

function document(bindings: readonly unknown[]) {
  setWorkerPostTestSink(() => {});
  const stored = new Set<string>();
  const peerMessages: unknown[] = [];
  const state = {
    config: { documentId: "document", bindings }, status: {}, closed: false, docAbort: new AbortController(), socket: null, frontier: null,
    channel: { postMessage: (message: unknown) => peerMessages.push(message) },
    pendingMutations: [] as MutationEnvelope[], outbox: [] as MutationEnvelope[], pendingBatches: new Map(), exactLocalEnvelopes: new Map(), ingestedMutationIds: new Set(), localOnly: new Map(),
    pendingDocumentBackboneBytes: 0, pendingDocumentBackboneMessages: 0, folderArchive: null, folderBootstrapped: false, canonicalFolderMirror: null, follows: () => false, followedPeer: false, peerEdits: new Set(),
  } as unknown as ArtifactState;
  bindDurableOutbox(state, { append: (records: readonly { id: string }[]) => records.forEach((record) => stored.add(record.id)), remove: (ids: readonly string[]) => ids.forEach((id) => stored.delete(id)) } as never);
  const admit = (id: string) => {
    const edit = { id, deps: [] } as unknown as MutationEnvelope;
    state.pendingMutations.push(edit);
    if (bindings.length > 1) queueOutbox(state, [edit]);
    else stored.add(id);
  };
  return { state, stored, admit, peerMessages };
}

async function withFolder(put: () => number, run: () => Promise<void>): Promise<void> {
  const original = globalThis.fetch;
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? put() : 204 })) as unknown as typeof fetch;
  try {
    await run();
  } finally {
    globalThis.fetch = original;
  }
}

test("folder settlement waits for the admitted archive write to be acknowledged", async () => {
  const { state, admit, peerMessages } = document([folder]);
  const original = globalThis.fetch, entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(null, { status: 204 });
    entered.resolve();
    await release.promise;
    return new Response(null, { status: 200 });
  }) as unknown as typeof fetch;
  try {
    admit("edit-1");
    const write = persistFolderArchive(state, folder, archive("one"));
    await entered.promise;
    let result: boolean | undefined;
    const settlement = settleFolderArchive(state, 5_000).then(value => { result = value; });
    await Promise.resolve();
    expect(result).toBeUndefined();
    expect(peerMessages).toEqual([]);
    release.resolve();
    await write;
    await settlement;
    expect(result).toBe(true);
    expect(folderWorkUnacknowledged(state)).toBe(false);
    expect(peerMessages).toEqual([{ kind: "stored", ids: ["edit-1"] }]);
  } finally { release.resolve(); globalThis.fetch = original; }
});

test("folder settlement refuses to claim an admitted edit when no archive is queued", async () => {
  const { state, admit } = document([folder]);
  admit("edit-1");
  expect(await settleFolderArchive(state, 5_000)).toBe(false);
  expect(folderWorkUnacknowledged(state)).toBe(true);
});

test("worker close preparation holds admission until the exact folder write is acknowledged", async () => {
  const { state, admit } = document([folder]);
  const original = globalThis.fetch, entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(null, { status: 204 });
    entered.resolve(); await release.promise; return new Response(null, { status: 200 });
  }) as unknown as typeof fetch;
  const receipts: { status: string; documentId: string; clientInstanceId: string; requestId: string }[] = [];
  const endpoint = createTsCloseEndpointV1({ lookup: id => id === "document" ? state : undefined, client: () => "client", settle: owner => settleFolderArchive(owner, 5_000), close: () => {}, post: receipt => receipts.push(receipt) });
  try {
    admit("edit-1");
    expect(endpoint.admit(state, () => persistFolderArchive(state, folder, archive("one")))).toBe(true);
    await entered.promise;
    endpoint.prepare({ documentId: "document", clientInstanceId: "client", requestId: "r1" });
    expect(endpoint.admit(state, async () => {})).toBe(false);
    expect(receipts).toEqual([]);
    release.resolve();
    for (let i = 0; i < 100 && receipts.length === 0; i++) await new Promise(resolve => setTimeout(resolve, 5));
    expect(receipts).toEqual([{ kind: "closeReceipt", documentId: "document", clientInstanceId: "client", requestId: "r1", status: "ready" }]);
    expect(folderWorkUnacknowledged(state)).toBe(false);
  } finally { release.resolve(); globalThis.fetch = original; }
});

for (const [name, bindings, kept] of [["a hub document keeps the edit until the hub acknowledges it", [folder, hub], 1], ["a folder document releases it once the folder wrote it", [folder], 0]] as const)
  test(name, async () => {
    const { state, stored, admit } = document(bindings);
    admit("edit-1");
    await withFolder(() => 200, () => persistFolderArchive(state, folder, archive("one")));
    expect([state.pendingMutations.length, stored.size, state.status.persisted, folderWorkUnacknowledged(state)]).toEqual([kept, kept, kept === 0, false]);
    if (kept === 0) return;
    settleCommittedEnvelopes(state, ["edit-1"]);
    expect([state.pendingMutations.length, stored.size]).toEqual([0, 0]);
  });

for (const [name, status, failure] of [["a full disk", 507, "quota-exceeded"], ["a lost permission", 403, "folder-write-failed"]] as const)
  test(`${name} keeps the edit, says so and is retried until the folder takes it`, async () => {
    const { state, stored, admit } = document([folder]);
    let answer: number = status;
    let puts = 0;
    admit("edit-1");
    await withFolder(() => ((puts += 1), answer), async () => {
      await persistFolderArchive(state, folder, archive("one"));
      expect([state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure?.code]).toEqual([1, 1, false, failure]);
      for (const locale of ["en", "de"]) expect(saveFailureTextV1(state.status.writeFailure!, locale).length).toBeGreaterThan(0);
      admit("edit-2");
      await persistFolderArchive(state, folder, archive("two"));
      expect([state.pendingMutations.length, puts]).toEqual([2, 2]);
      answer = 200;
      for (let turn = 0; turn < 600 && state.pendingMutations.length > 0; turn += 1) await new Promise((resolve) => setTimeout(resolve, 10));
      expect([state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure]).toEqual([0, 0, true, undefined]);
    });
  });

test("an archive that cannot be decoded is never written, keeps the edit and does not block a later good one", async () => {
  const { state, stored, admit } = document([folder]);
  let puts = 0;
  admit("edit-1");
  await withFolder(() => ((puts += 1), 200), async () => {
    await persistFolderArchive(state, folder, new Uint8Array([1, 2, 3]));
    expect([puts, state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure?.code]).toEqual([0, 1, 1, false, "folder-write-failed"]);
    admit("edit-2");
    await persistFolderArchive(state, folder, archive("two"));
    expect([puts, state.pendingMutations.length, stored.size, state.status.persisted]).toEqual([1, 0, 0, true]);
  });
});

test("an edit admitted after the capture never counts as written by the archive that was being encoded", async () => {
  const { state, stored, admit } = document([folder]);
  admit("edit-1");
  captureFolderCoverage(state);
  admit("edit-2");
  await withFolder(() => 200, () => persistFolderArchive(state, folder, archive("one"), takeFolderCoverage(state)));
  expect([state.pendingMutations.map((edit) => edit.id), [...stored], state.status.persisted]).toEqual([["edit-2"], ["edit-2"], false]);
  await withFolder(() => 200, () => persistFolderArchive(state, folder, archive("two"), takeFolderCoverage(state)));
  expect([state.pendingMutations.length, stored.size, state.status.persisted]).toEqual([0, 0, true]);
});

test("close and discard removes the outbox records and cancels the waiting retry", async () => {
  const { state, stored, admit } = document([folder, hub]);
  let puts = 0;
  admit("edit-1");
  await withFolder(() => ((puts += 1), 507), async () => {
    await persistFolderArchive(state, folder, archive("one"));
    discardUnsavedEdits(state);
    await new Promise((resolve) => setTimeout(resolve, 500));
    expect([puts, state.pendingMutations.length, state.outbox.length, stored.size, folderWorkUnacknowledged(state)]).toEqual([1, 0, 0, 0, false]);
  });
});

test("a follower settles only the exact stored peer IDs through its channel", async () => {
  const { state, admit } = document([folder]);
  state.followedPeer = true;
  admit("covered"); admit("still-pending");
  state.peerEdits.add("peer-covered"); state.peerEdits.add("peer-late");
  listenToPeers(state);
  const send = async (ids: unknown) => { await state.channel.onmessage!({data: {kind:"stored", ids}} as MessageEvent); };
  await send(["covered", 4]);
  expect(state.pendingMutations.map(row => row.id)).toEqual(["covered", "still-pending"]);
  expect([...state.peerEdits]).toEqual(["peer-covered", "peer-late"]);
  await send(["unknown", "covered", "peer-covered", "covered"]);
  expect(state.pendingMutations.map(row => row.id)).toEqual(["still-pending"]);
  expect([...state.peerEdits]).toEqual(["peer-late"]);
  await send(["covered"]);
  expect(state.pendingMutations.map(row => row.id)).toEqual(["still-pending"]);
});

import { Database } from "bun:sqlite";
import { artifacts } from "../../🧾️document-state/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import { DocumentBrowserActorReservation } from "../../🧷️actor-reservation/🟦️.ts";
import { transferTrackedLegacySendsV1 } from "../../📬️tracked-legacy-send/🟦️.ts";
import retirementFixture from "./retirement.json";

test("detached folder archive write transfers to a later actor until durable acknowledgement",async()=>{
 const {state,admit}=document([folder]);const mutable=state as any;mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=null;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const original=globalThis.fetch,entered=Promise.withResolvers<void>(),end=Promise.withResolvers<void>(),db=new Database(":memory:");db.run("CREATE TABLE durable (id INTEGER)");globalThis.fetch=(async(_url:string,init?:RequestInit)=>{if(init?.method!=="PUT")return new Response(null,{status:204});db.run("INSERT INTO durable VALUES (1)");entered.resolve();await end.promise;db.run("DELETE FROM durable");return new Response(null,{status:200})}) as typeof fetch;
 try{const write=persistFolderArchive(state,folder,archive("test"));await entered.promise;const barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.browserActorReservation=actor;transferTrackedLegacySendsV1(state,actor);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});await Promise.resolve();expect((db.query("SELECT count(*) AS n FROM durable").get() as any).n).toBe(1);expect(ready).toBe(false);end.resolve();await write;expect(await Promise.race([wait,new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(true);expect((db.query("SELECT count(*) AS n FROM durable").get() as any).n).toBe(0);pause.release();}finally{end.resolve();globalThis.fetch=original;artifacts.delete(mutable.runtimeKey);db.close();}
});
test("a refused detached write invalidates readiness while preserving its retry",async()=>{
 const {state,admit}=document([folder]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const original=globalThis.fetch;globalThis.fetch=(async(_url:string,init?:RequestInit)=>new Response(null,{status:init?.method==="PUT"?503:204})) as typeof fetch;
 try{await persistFolderArchive(state,folder,archive("test"));const pause=barrier.pause()!;expect(await Promise.race([pause.wait(new AbortController().signal),new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(false);expect(folderWorkUnacknowledged(state)).toBe(true);pause.release();}finally{discardUnsavedEdits(state);globalThis.fetch=original;artifacts.delete(mutable.runtimeKey);}
});

test("refused write before actor attachment invalidates the future reservation",async()=>{
 const {state,admit}=document([folder]);const mutable=state as any;mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=null;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const original=globalThis.fetch;globalThis.fetch=(async(_url:string,init?:RequestInit)=>new Response(null,{status:init?.method==="PUT"?503:204})) as typeof fetch;
 try{await persistFolderArchive(state,folder,archive("test"));const barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.browserActorReservation=actor;transferTrackedLegacySendsV1(state,actor);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();}finally{discardUnsavedEdits(state);globalThis.fetch=original;artifacts.delete(mutable.runtimeKey);}
});

test("a second archive write during pause invalidates readiness but is still persisted",async()=>{
 const {state,admit}=document([folder]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const original=globalThis.fetch,entered=Promise.withResolvers<void>(),end=Promise.withResolvers<void>();let writes=0;globalThis.fetch=(async(_url:string,init?:RequestInit)=>{if(init?.method!=="PUT")return new Response(null,{status:204});writes++;if(writes===1){entered.resolve();await end.promise}return new Response(null,{status:200})}) as typeof fetch;
 try{const first=persistFolderArchive(state,folder,archive("first"));await entered.promise;const pause=barrier.pause()!;const next=persistFolderArchive(state,folder,archive("next"));expect(await pause.wait(new AbortController().signal)).toBe(false);end.resolve();await Promise.all([first,next]);expect(writes).toBe(2);pause.release();}finally{end.resolve();discardUnsavedEdits(state);globalThis.fetch=original;artifacts.delete(mutable.runtimeKey);}
});

import { handleHubFrame } from "../../📡️hub-frames/🟦️.ts";
test("real hub rejection holds exact actor until its retraction is delivered",async()=>{
 const {state,admit}=document([hub]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),entered=Promise.withResolvers<void>(),end=Promise.withResolvers<void>(),db=new Database(":memory:");db.run("CREATE TABLE correction (id INTEGER)");actor.hub={session:{mutationBarrier:barrier}};actor.receiveBackbone=async()=>{db.run("INSERT INTO correction VALUES (1)");entered.resolve();await end.promise;db.run("DELETE FROM correction")};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const row=state.pendingMutations[0]!;state.outbox=[];state.pendingBatches.set(71,[row]);const frame={Ack:{batch_id:71,frontier:{},stages:[{Applied:{outcome:{Rejected:{reason:"refused",messages:[]}}}}]}};
 try{const applying=handleHubFrame(state,frame as never);await entered.promise;const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});await Promise.resolve();expect((db.query("SELECT count(*) AS n FROM correction").get() as any).n).toBe(1);expect(ready).toBe(false);end.resolve();await applying;expect((db.query("SELECT count(*) AS n FROM correction").get() as any).n).toBe(0);expect(await wait).toBe(false);pause.release();}finally{end.resolve();artifacts.delete(mutable.runtimeKey);db.close();}
});

test("accepted hub acknowledgement preserves exact owner readiness",async()=>{
 const {state,admit}=document([hub]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const row=state.pendingMutations[0]!;state.outbox=[];state.pendingBatches.set(72,[row]);
 try{await handleHubFrame(state,{Ack:{batch_id:72,frontier:{},stages:[{Applied:{outcome:"Accepted"}}]}} as never);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(true);expect(state.pendingMutations).toHaveLength(0);pause.release();}finally{artifacts.delete(mutable.runtimeKey)}
});
test("socket replacement during hub acknowledgement cannot certify the actor",async()=>{
 const {state}=document([hub]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);
 try{const applying=handleHubFrame(state,{Ack:{batch_id:73,frontier:{},stages:[]}} as never);mutable.socket={} as any;await applying;const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();}finally{artifacts.delete(mutable.runtimeKey)}
});
test("hub rejection before actor attachment remains unconfirmed for a later reservation",async()=>{
 const {state,admit}=document([hub]);const mutable=state as any;mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=null;artifacts.set(mutable.runtimeKey,state);admit(retirementFixture.edit);const row=state.pendingMutations[0]!;state.outbox=[];state.pendingBatches.set(74,[row]);
 try{await handleHubFrame(state,{Ack:{batch_id:74,frontier:{},stages:[{Applied:{outcome:{Rejected:{reason:"refused",messages:[]}}}}]}} as never);const barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};mutable.browserActorReservation=actor;transferTrackedLegacySendsV1(state,actor);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();}finally{artifacts.delete(mutable.runtimeKey)}
});

import { exactWireEnvelope, toWireEnvelope } from "../../🌉️wire-bridge/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
test("real hub Commands hold actor accounting until exact backbone delivery",async()=>{
 const {state}=document([hub]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),entered=Promise.withResolvers<void>(),end=Promise.withResolvers<void>();actor.hub={session:{mutationBarrier:barrier}};const deliver=async()=>{entered.resolve();await end.promise;};actor.receiveBackbone=deliver;mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);
 const domain={id:"remote-1",actor:"remote",document:"document",schemaVersion:"fixture.schema",deps:[],payloadHash:"0",diff:{schemaId:"fixture.schema",payload:{value:1}},inverse:{targetOperation:"remote-1",inverseDiff:{schemaId:"fixture.schema",payload:null},baseVersion:0,dependencies:[],undoPolicy:"exactBaseOnly"}};const wire=toWireEnvelope(domain as never,{actor:1,physical_ms:1,logical:1}),batch=encodeDocumentBackboneEnvelopeBatchExact([exactWireEnvelope(wire)]),frame={Commands:{envelopes:[wire],frontier:{}}};
 try{const applying=handleHubFrame(state,frame as never,null,null,batch);await entered.promise;const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});await Promise.resolve();expect(ready).toBe(false);end.resolve();await applying;expect(await Promise.race([wait,new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(false);pause.release();}finally{end.resolve();artifacts.delete(mutable.runtimeKey);}
});


test("archive application receipt retains the exact actor until the renderer applies it",async()=>{
 const {state}=document([folder]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),messages:any[]=[];actor.hub={session:{mutationBarrier:barrier}};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=actor;artifacts.set(mutable.runtimeKey,state);setWorkerPostTestSink((message:any)=>messages.push(message));
 try { const {publishTrackedArchiveV1,receiveArchiveApplicationV1}=await import("../../📁️folder/📬️archive-receipt/🟦️.ts"); publishTrackedArchiveV1(state,archive("one")); const posted=messages.find(x=>x.event?.kind==="documentArchiveReplaced"),pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let settled=false;void wait.then(()=>{settled=true});await Promise.resolve();expect(settled).toBe(false);expect(receiveArchiveApplicationV1(state,{clientInstanceId:"foreign",receiptId:posted.archiveReceiptId,status:"applied"})).toBe(false);expect(receiveArchiveApplicationV1(state,{clientInstanceId:mutable.openClientInstanceId,receiptId:posted.archiveReceiptId,status:"applied"})).toBe(true);expect(await wait).toBe(true);pause.release(); } finally {artifacts.delete(mutable.runtimeKey);}
});


test("folder poll publishes the renderer receipt and holds the exact actor",async()=>{
 const {state}=document([folder]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),messages:any[]=[],old=globalThis.fetch;actor.hub={session:{mutationBarrier:barrier}};Object.assign(mutable,{runtimeKey:retirementFixture.runtime,openClientInstanceId:retirementFixture.client,browserActorReservation:actor,facetBacklog:[],pendingBatches:new Map(),folderArchive:null,folderBootstrapped:false});artifacts.set(mutable.runtimeKey,state);setWorkerPostTestSink((m:any)=>messages.push(m));globalThis.fetch=(async()=>new Response(archive("external"),{status:200})) as typeof fetch;
 try { const {pollFolderOnce}=await import("../../📁️folder/🟦️.ts");const {receiveArchiveApplicationV1}=await import("../../📁️folder/📬️archive-receipt/🟦️.ts");await pollFolderOnce(state,folder);const event=messages.find(x=>x.event?.kind==="documentArchiveReplaced");expect(event?.archiveReceiptId).toBeGreaterThan(0);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let done=false;void wait.then(()=>{done=true});await Promise.resolve();expect(done).toBe(false);expect(receiveArchiveApplicationV1(state,{clientInstanceId:mutable.openClientInstanceId,receiptId:event.archiveReceiptId,status:"applied"})).toBe(true);expect(await wait).toBe(true);pause.release(); } finally {mutable.docAbort.abort();globalThis.fetch=old;artifacts.delete(mutable.runtimeKey);}
});


test("detached folder archive receipt transfers to the later exact actor",async()=>{
 const {state}=document([folder]);const mutable=state as any,barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),messages:any[]=[];actor.hub={session:{mutationBarrier:barrier}};mutable.runtimeKey=retirementFixture.runtime;mutable.openClientInstanceId=retirementFixture.client;mutable.browserActorReservation=null;artifacts.set(mutable.runtimeKey,state);setWorkerPostTestSink((message:any)=>messages.push(message));
 try{const {publishTrackedArchiveV1,receiveArchiveApplicationV1}=await import("../../📁️folder/📬️archive-receipt/🟦️.ts");publishTrackedArchiveV1(state,archive("detached"));const posted=messages.find(x=>x.event?.kind==="documentArchiveReplaced");expect(posted.archiveReceiptId).toBeGreaterThan(0);mutable.browserActorReservation=actor;transferTrackedLegacySendsV1(state,actor);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let settled=false;void wait.then(()=>{settled=true});await Promise.resolve();expect(settled).toBe(false);expect(receiveArchiveApplicationV1(state,{clientInstanceId:"foreign",receiptId:posted.archiveReceiptId,status:"applied"})).toBe(false);expect(receiveArchiveApplicationV1(state,{clientInstanceId:mutable.openClientInstanceId,receiptId:posted.archiveReceiptId,status:"applied"})).toBe(true);expect(await wait).toBe(true);pause.release()}finally{mutable.docAbort.abort();artifacts.delete(mutable.runtimeKey)}
});
