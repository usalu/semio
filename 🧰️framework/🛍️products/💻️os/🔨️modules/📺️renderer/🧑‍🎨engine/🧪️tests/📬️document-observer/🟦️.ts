import { FolderArchivePersistenceV1 } from "../../🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { publishTrackedArchiveV1, receiveArchiveApplicationV1 } from "../../../../🏪️store/👷️worker/📁️folder/📬️archive-receipt/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { DocumentBrowserActorReservation } from "../../../../🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../../../🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import { encodeBackboneWorkerResponse, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, decodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
/** 📬️ Observed local readback also reaches the actual active document handler. */
import Ajv from "ajv";
import { afterAll, beforeAll, expect, it, vi } from "vitest";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { handleDocumentEventMessage, routeLocalDocumentObserverV1 } from "../../🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts";
import fixture from "./🔣️.json";
import { trackSubmittedByteFileV1 } from "../../🧱️elements/🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
beforeAll(() => { if (typeof globalThis.window === "undefined") vi.stubGlobal("window", {}); });
afterAll(() => vi.unstubAllGlobals());


it("validates the neutral observer routing corpus", () => { expect(new Ajv().validate(fixture.schema, fixture.cases)).toBe(true); });
for (const row of fixture.cases) it(row.name, () => {
  const status = vi.fn(), archive = vi.fn(), dispatch = vi.fn();
  const owners = { current: new Map([[row.observerClient, { status, archive }]]) };
  const sessions = { current: new Map(row.activeClient === null ? [] : [["document", { clientInstanceId: row.activeClient, persistence: new FolderArchivePersistenceV1(async () => {}) }]]) };
  const message = { kind: "event", documentId: "document", clientInstanceId: row.messageClient, event: { kind: "status", ...row.status } };
  const consumed = routeLocalDocumentObserverV1({ localDocumentOwnersRef: owners, openDocumentSessionsRef: sessions, message } as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0]);
  expect(consumed).toBe(row.consumed);
  expect(status.mock.calls).toEqual(row.observed ? [[row.persisted]] : []);
  if (!consumed) handleDocumentEventMessage({ openDocumentSessionsRef: sessions, dispatch, message } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);
  if (row.dispatched) {
    expect(dispatch).toHaveBeenCalledWith({ type: "SET_SYNC_STATUS_FOR_DOCUMENT", documentId: "document", status: row.status });
    expect(Object.hasOwn(dispatch.mock.calls[0]![0].status, "writeFailure")).toBe(Object.hasOwn(row.status, "writeFailure"));
  } else expect(dispatch).not.toHaveBeenCalled();
});
it("delivers unchanged archive bytes to the observer and real ordinary archive bootstrap", async () => {
  const pack = { parent_pack: new Uint8Array([1, 2]), parent_spr: new Uint8Array([3, 4]), members: [] };
  const bytes = encodeDocumentArchiveBytes(pack), observed = vi.fn(), restored = vi.fn(async (..._args: unknown[]) => "held" as const);
  const bootstrap = vi.fn(), dispatch = vi.fn();
  const entry = { documentId: "document", clientInstanceId: "live", plugin: {}, session: { pluginId: "stdio", instanceId: 7, app: { id: "text", label: { en: "Text" } } }, persistenceBindings: [], persistence: new FolderArchivePersistenceV1(async () => {}), readBack: { archive: restored }, creationMount: null, rejectReady: vi.fn() };
  const sessions = { current: new Map([["document", entry]]) };
  const message = { kind: "event", documentId: "document", clientInstanceId: "live", event: { kind: "documentArchiveReplaced", archive: bytes } };
  const consumed = routeLocalDocumentObserverV1({ localDocumentOwnersRef: { current: new Map([["live", { archive: observed }]]) }, openDocumentSessionsRef: sessions, message } as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0]);
  expect(consumed).toBe(false); expect(observed).toHaveBeenCalledWith(bytes);
  handleDocumentEventMessage({
    openDocumentSessionsRef: sessions, dispatch, message, uiTerminologyRef: { current: "native" }, uiLocaleRef: { current: "en" },
    core: { sessionRef: { current: null }, documents: { takesLoadedArchiveV1: () => false }, localDocumentOwnerRegistry: { acquire: () => ({}) }, localSourceRevisions: { acquire: () => null } },
    documentArchivePorts: () => ({}), rebootstrapDiscardedSessionsRef: { current: new Map() }, setBootstrapUiByDocument: bootstrap,
  } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);
  await vi.waitFor(() => expect(bootstrap).toHaveBeenCalledTimes(1));
  expect(restored.mock.calls[0]?.[0]).toEqual(pack);
  expect(entry.rejectReady).not.toHaveBeenCalled();
});

it("delivers a held archive acknowledgement to the save waiter without reloading the open document", async () => {
  const bytes = encodeDocumentArchiveBytes({ parent_pack: [9], parent_spr: [], members: [] }), observed = vi.fn(), restored = vi.fn(async () => "held" as const), bootstrap = vi.fn();
  const entry = { documentId: "document", clientInstanceId: "live", plugin: {}, session: { pluginId: "stdio", instanceId: 7, app: { id: "text", label: { en: "Text" } } }, persistenceBindings: [], persistence: new FolderArchivePersistenceV1(async () => {}), readBack: { archive: restored }, creationMount: null, rejectReady: vi.fn() };
  const sessions = { current: new Map([["document", entry]]) };
  const message = { kind: "event", documentId: "document", clientInstanceId: "live", event: { kind: "documentArchiveHeld", archive: bytes } };
  const consumed = routeLocalDocumentObserverV1({ localDocumentOwnersRef: { current: new Map([["live", { archive: observed }]]) }, openDocumentSessionsRef: sessions, message } as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0]);
  expect(consumed).toBe(false);
  expect(observed).toHaveBeenCalledWith(bytes);
  handleDocumentEventMessage({
    openDocumentSessionsRef: sessions, dispatch: vi.fn(), message, uiTerminologyRef: { current: "native" }, uiLocaleRef: { current: "en" },
    core: { sessionRef: { current: null }, documents: { takesLoadedArchiveV1: () => false }, localDocumentOwnerRegistry: { acquire: () => ({}) }, localSourceRevisions: { acquire: () => null } },
    documentArchivePorts: () => ({}), rebootstrapDiscardedSessionsRef: { current: new Map() }, setBootstrapUiByDocument: bootstrap,
  } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);
  await Promise.resolve();
  expect(restored).not.toHaveBeenCalled();
  expect(bootstrap).not.toHaveBeenCalled();
});
it("leaves non-event messages and unrelated clients to the normal route", () => {
  const status = vi.fn();
  const port = { localDocumentOwnersRef: { current: new Map([["live", { status }]]) }, openDocumentSessionsRef: { current: new Map() }, message: { kind: "stopped" } };
  expect(routeLocalDocumentObserverV1(port as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0])).toBe(false);
  expect(status).not.toHaveBeenCalled();
});

it("requires the scoped runtime key rather than a same-client unscoped entry", () => {
  const message = { kind: "event", documentId: "document", clientInstanceId: "live", scope: { spaceId: "space", documentId: "document" }, event: { kind: "status", persisted: true, pendingMutations: 0, remote: { kind: "detached" } } };
  const status = vi.fn();
  const port = { localDocumentOwnersRef: { current: new Map([["live", { status }]]) }, openDocumentSessionsRef: { current: new Map([["document", { clientInstanceId: "live" }]]) }, message };
  expect(routeLocalDocumentObserverV1(port as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0])).toBe(true);
  expect(status).toHaveBeenCalledWith(true);
  message.scope.documentId = "different";
  expect(routeLocalDocumentObserverV1(port as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0])).toBe(true);
});
it("accepts status-only observers without consuming active archive delivery", () => {
  const message = { kind: "event", documentId: "document", clientInstanceId: "live", event: { kind: "documentArchiveReplaced", archive: new Uint8Array([1, 2]) } };
  expect(routeLocalDocumentObserverV1({ localDocumentOwnersRef: { current: new Map([["live", { status: vi.fn() }]]) }, openDocumentSessionsRef: { current: new Map([["document", { clientInstanceId: "live" }]]) }, message } as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0])).toBe(false);
});

it("delivers empty-folder bootstrap to the writer for that client", () => {
  const absent = vi.fn(), archive = vi.fn();
  const message = { kind: "event", documentId: "document", clientInstanceId: "writer", event: { kind: "documentArchiveAbsent" } };
  const port = { localDocumentOwnersRef: { current: new Map([["writer", { absent, archive }]]) }, openDocumentSessionsRef: { current: new Map() } };
  expect(routeLocalDocumentObserverV1({ ...port, message } as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0])).toBe(true);
  expect(absent).toHaveBeenCalledTimes(1);
  expect(archive).not.toHaveBeenCalled();
  expect(routeLocalDocumentObserverV1({ ...port, message: { ...message, clientInstanceId: "unrelated" } } as unknown as Parameters<typeof routeLocalDocumentObserverV1>[0])).toBe(false);
  expect(absent).toHaveBeenCalledTimes(1);
});

it("retires a whole picker tree only on a durable acknowledgement for its attached browser writer", async () => {
  const draft = { documentId: "document", clientInstanceId: "owner", plugin: {}, persistence: new FolderArchivePersistenceV1(async () => {}), persistenceBindings: [
    { kind: "browser", dataClass: "persistedLocalOnly", key: "library-key", epoch: 5 },
  ] };
  const sessions = { current: new Map([["document", draft]]) };
  const release = vi.fn(async () => {});
  const hashes = ["a".repeat(64), "b".repeat(64)];
  const saved = vi.fn(async (_key: string) => hashes.slice(0, 1));
  const live = vi.fn(() => false);
  trackSubmittedByteFileV1(draft, { url: `semio-blob:${hashes[0]}:65537b`, hashes: new Set(hashes), release });
  const archive = encodeDocumentArchiveBytes({ parent_pack: [7], parent_spr: [], members: [] });
  const notify = (clientInstanceId: string) => handleDocumentEventMessage({
    openDocumentSessionsRef: sessions,
    message: { kind: "event", documentId: "document", clientInstanceId, event: { kind: "documentArchiveHeld", archive } },
    core: { sessionRef: { current: null }, documents: { browserWriteGoneV1: live, savedBrowserBlobHashesV1: saved, withSavedBrowserBlobCustodyV1: async (_key: string, _hashes: readonly string[], current: () => boolean, release: () => Promise<boolean>) => current() && release() } },
  } as unknown as Parameters<typeof handleDocumentEventMessage>[0]);

  notify("retired");
  expect(saved).not.toHaveBeenCalled();
  notify("owner");
  await vi.waitFor(() => expect(saved).toHaveBeenCalledWith("library-key"));
  expect(release).not.toHaveBeenCalled();
  saved.mockResolvedValue(hashes);
  live.mockReturnValue(true);
  notify("owner");
  expect(saved).toHaveBeenCalledTimes(1);
  live.mockReturnValue(false);
  notify("owner");
  await vi.waitFor(() => expect(release).toHaveBeenCalledTimes(1));
  notify("owner");
  expect(saved).toHaveBeenCalledTimes(2);
});


it("acknowledges exact folder archive only after the actual renderer has held it", async () => {
 const client="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", runtime="archive-receipt-test", barrier=new ActorMutationBarrierV1(8), actor=Object.create(DocumentBrowserActorReservation.prototype), gate=Promise.withResolvers<void>();
 actor.hub={session:{mutationBarrier:barrier}};
 const state:any={runtimeKey:runtime,config:{documentId:runtime,bindings:[]},openClientInstanceId:client,browserActorReservation:actor,closed:false,docAbort:new AbortController()};
 const entry={documentId:runtime,clientInstanceId:client,plugin:{},session:{pluginId:"stdio",instanceId:7,app:{id:"text",label:{en:"Text"}}},persistenceBindings:[],persistence:new FolderArchivePersistenceV1(async () => {}),readBack:{archive:async()=>{await gate.promise;return "held" as const}},creationMount:null,rejectReady:vi.fn()};
 const sessions={current:new Map([[runtime,entry]])}, posted:any[]=[];artifacts.set(runtime,state);setWorkerPostTestSink((value:any)=>posted.push(value));
 try {
  publishTrackedArchiveV1(state,encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]}));
  const message:any=decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(posted[0]));
  const sent=vi.fn((status:"applied"|"unavailable")=>{const request:any=decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({kind:"document-archive-application-receipt",documentId:runtime,clientInstanceId:client,receiptId:message.archiveReceiptId,status}));receiveArchiveApplicationV1(state,request)});
  handleDocumentEventMessage({openDocumentSessionsRef:sessions,dispatch:vi.fn(),message,archiveApplicationReceipt:sent,uiTerminologyRef:{current:"native"},uiLocaleRef:{current:"en"},core:{sessionRef:{current:null},documents:{takesLoadedArchiveV1:()=>false},localDocumentOwnerRegistry:{acquire:()=>({})},localSourceRevisions:{acquire:()=>null}},documentArchivePorts:()=>({}),rebootstrapDiscardedSessionsRef:{current:new Map()},setBootstrapUiByDocument:vi.fn()} as any);
  const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let resolved=false;void wait.then(()=>{resolved=true});await Promise.resolve();expect(sent).not.toHaveBeenCalled();expect(resolved).toBe(false);gate.resolve();await vi.waitFor(()=>expect(sent).toHaveBeenCalledWith("applied", undefined));expect(await wait).toBe(true);pause.release();
 } finally { gate.resolve();state.docAbort.abort();artifacts.delete(runtime);setWorkerPostTestSink(()=>{}); }
});


it("refuses an archive receipt when its session retires during the read-back", async () => {
 const gate=Promise.withResolvers<void>(),receipt=vi.fn(),key="retired-drawing",client="live";
 const entry={documentId:key,clientInstanceId:client,plugin:{},session:{pluginId:"stdio",instanceId:7,app:{id:"text",label:{en:"Text"}}},persistenceBindings:[],persistence:new FolderArchivePersistenceV1(async () => {}),readBack:{archive:async()=>{await gate.promise;return "held" as const}},creationMount:null,rejectReady:vi.fn()};const sessions={current:new Map([[key,entry]])};
 handleDocumentEventMessage({openDocumentSessionsRef:sessions,dispatch:vi.fn(),message:{kind:"event",documentId:key,clientInstanceId:client,event:{kind:"documentArchiveReplaced",archive:encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]})}},archiveApplicationReceipt:receipt,uiTerminologyRef:{current:"native"},uiLocaleRef:{current:"en"},core:{sessionRef:{current:null},documents:{takesLoadedArchiveV1:()=>false},localDocumentOwnerRegistry:{acquire:()=>({})},localSourceRevisions:{acquire:()=>null}},documentArchivePorts:()=>({}),rebootstrapDiscardedSessionsRef:{current:new Map()},setBootstrapUiByDocument:vi.fn()} as any);
 await Promise.resolve();expect(receipt).not.toHaveBeenCalled();sessions.current.delete(key);gate.resolve();await vi.waitFor(()=>expect(receipt).toHaveBeenCalledWith("unavailable"));expect(receipt).toHaveBeenCalledTimes(1);
});
