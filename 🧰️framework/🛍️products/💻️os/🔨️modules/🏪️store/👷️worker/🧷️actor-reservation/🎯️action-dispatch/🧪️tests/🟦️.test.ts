import {createBrowserActorAppCommandRequestV1} from "../../../../../../../../🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts";
import { DocumentBrowserActorReservation } from "../../🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import {WorkerWitnessReceiversV1} from "../../📥️commit-witness/🟦️.ts";
import {commitWitnessAdmittedV1} from "../../../🪪️execution-lease/🟦️.ts";
import {COMMIT_WITNESS_UNAVAILABLE} from "../🟦️.ts";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { browserActorActionOwnerMatchesV1, parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1, type SignedOriginalMediaFrame } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { ReservationActionDispatch } from "../🟦️.ts";
import { ReservationPollLanes } from "../../🛤️poll-lanes/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json" with { type: "json" };
import {SignedOriginalMediaOwner} from "../../📥️original-media/🟦️.ts";
import { PickerActionRegistry } from "../../📥️original-media/action-owner.ts";
import { SignedOriginalMediaTransfer } from "../../📥️original-media/crossing.ts";
import { ClaimedDownloadRegistry } from "../../📤️turn-effects/download-claims.ts";
import mediaLoan from "../../📥️original-media/🧬️schema/🧫️fixture.json" with {type:"json"};

const packet = (actionSequence: number, operationId = fixture.operationId) => ({
  ...fixture.owner, actionSequence, kind: "browser-actor-action", payload: { kind: "segmented-download", operationId },
});

test("worker crosses the exact raw WIT media receipt and waits through pending cancellation", async () => {
  const child = {};
  const owner = new SignedOriginalMediaOwner(mediaLoan.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
  const transfer = new SignedOriginalMediaTransfer(owner);
  const cross = (frame: SignedOriginalMediaFrame, step: Parameters<typeof transfer.advance>[1]) => transfer.advance({ kind: "original-media", issued: mediaLoan, frame }, step);
  const ack = (phase: string, result: string, seq: bigint, extent: number, pageIndex: number | null = null) => ({
    kind: 0, originalMediaAck: { loan: mediaLoan.loan, owner: 0n, seq, kind: mediaLoan.kind, extent, phase, pageIndex, result },
  });

  transfer.register(mediaLoan, 4);
  await cross({ phase: "begin", name: "a.png", mediaType: "image/png", extent: 1 }, async (offered, observe) => {
    expect(offered?.events).toMatchObject([{ tag: "original-media-control", val: { seq: 4n, extent: 1, control: { tag: "begin" } } }]);
    observe(ack("begin", "accepted", 4n, 1));
  });
  await cross({ phase: "page", index: 0, bytes: [7] }, async (offered, observe) => {
    expect(offered?.page?.cursor).toMatchObject({ seq: 4n, metadata: 1, pageIndex: 0 });
    expect(offered?.page?.bytes).toEqual(Uint8Array.of(7));
    observe(ack("page", "accepted", 4n, 1, 0));
  });
  let polls = 0;
  const cancelled = await cross({ phase: "cancel" }, async (offered, observe) => {
    if (++polls === 1) {
      expect(offered?.events).toMatchObject([{ tag: "original-media-control", val: { seq: 4n, extent: 1, control: { tag: "cancel" } } }]);
      observe(ack("cancel", "pending", 4n, 1));
      expect(owner.verify(mediaLoan).actionSequence).toBe(4);
    } else {
      expect(offered).toBeUndefined();
      observe(ack("cancel", "accepted", 4n, 1));
    }
  });
  expect(polls).toBe(2);
  expect(cancelled.receipt.result).toBe("accepted");
  expect(() => owner.verify(mediaLoan)).toThrow("signed-original-media.stale-owner");

  expect(() => transfer.register(mediaLoan, 5)).toThrow("loan-reused");
  const next = { ...mediaLoan, loan: { ...mediaLoan.loan, operationId: "0000000000000003" } };
  transfer.register(next, 5);
  const stale = await transfer.advance({ kind: "original-media", issued: next, frame: { phase: "cancel" } }, async (offered, observe) => {
    expect(offered?.events).toMatchObject([{ tag: "original-media-control", val: { seq: 5n, extent: 0, control: { tag: "cancel" } } }]);
    const reply = ack("cancel", "stale", 5n, 0);
    observe({ ...reply, originalMediaAck: { ...reply.originalMediaAck, loan: next.loan } });
  });
  expect(stale.receipt.result).toBe("stale");
  expect(() => owner.verify(next)).toThrow("signed-original-media.stale-owner");
});

function setup(retireAfter = false) {
  let current = true;
  const calls: [string[], unknown[]][] = [];
  const child = {
    async invoke(path: string[], args: unknown[]) {
      calls.push([path, args]);
      const expected = fixture.chunks[calls.length - 1]!;
      if (retireAfter) current = false;
      return expected === null ? undefined : { tag: "some", val: Uint8Array.from(expected) };
    },
  };
  const session = {
    mutationBarrier: new ActorMutationBarrierV1(8),
    pendingUiPatch: null, viewRefresh: null, child, closed: false, pollTail: Promise.resolve(), turnTail: Promise.resolve(),
    lease: { fields: () => ({ scope: fixture.owner.scope, surface: { surfaceId: fixture.owner.verifiedSurfaceId, windowKindId: "terrain" } }) },
    renderedSurfaceRevisions: new Map([["terrain", 3]]), generation: BigInt(fixture.owner.activationGeneration),
    lastActionSequence: 0,
  };
  const hub = {
    session, backbone: { assertDocumentOwnerCurrent() { if (!current) throw new Error("owner retired"); } },
  } as unknown as ConstructorParameters<typeof ReservationActionDispatch>[0];
  Object.assign(hub, { lanes: new ReservationPollLanes(hub) });
  const dispatch = new ReservationActionDispatch(hub);
  return { dispatch, calls, retire: () => { current = false; } };
}

test("the scoped lane drains the existing guest lease once per packet including EOF", async () => {
  const { dispatch, calls } = setup();
  const ajv = new Ajv({ strict: true });
  ajv.addSchema(schema);
  const requestSchema = ajv.getSchema(schema.$id + "#/definitions/request")!;
  const resultSchema = ajv.getSchema(schema.$id + "#/definitions/result")!;
  let mailbox: BrowserActorActionMailboxV1;
  mailbox = new BrowserActorActionMailboxV1(request => {
    expect(requestSchema(request)).toBe(true);
    const received = decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({ ...request, clientInstanceId: fixture.clientInstanceId }));
    if (received.kind !== "browser-actor-action") throw new Error("wrong action envelope");
    const { clientInstanceId, ...action } = received;
    void dispatch.dispatchAction(action).then(result => {
      expect(resultSchema(result)).toBe(true);
      const reply = decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...result, clientInstanceId }));
      if (reply.kind !== "browser-actor-action-result") throw new Error("wrong result envelope");
      const { clientInstanceId: recipient, ...receipt } = reply;
      expect(recipient).toBe(fixture.clientInstanceId);
      expect(mailbox.settle(receipt)).toBe(true);
    });
  });
  const owner = parseBrowserActorActionRequestV1(packet(1));
  for (const bytes of fixture.chunks) {
    const actual = await mailbox.takeSegmentedDownloadChunk(owner, BigInt(fixture.operationId));
    expect(actual).toEqual(bytes === null ? undefined : Uint8Array.from(bytes));
  }
  expect(calls).toEqual(fixture.chunks.map(() => [["jobs", "takeSegmentedDownloadChunk"], [0, BigInt(fixture.operationId)]]));
  const replay = await dispatch.dispatchAction(parseBrowserActorActionRequestV1(packet(fixture.replaySequence)));
  expect(replay.outcome).toBe("rejected");
  expect(calls).toHaveLength(fixture.chunks.length);
});

test("foreign, unpainted or retired owners cannot gain a download chunk", async () => {
  for (const stale of fixture.staleCases) {
    const { dispatch, calls, retire } = setup(stale === "retire-after");
    const request = packet(1);
    if (stale === "documentId") request.scope = { ...request.scope, documentId: "other-grid" };
    if (stale === "activationGeneration") request.activationGeneration = "13";
    if (stale === "instanceId") request.instanceId = 1;
    if (stale === "surfaceRevision") request.surfaceRevision = 4;
    if (stale === "retire-before") retire();
    const result = await dispatch.dispatchAction(parseBrowserActorActionRequestV1(request));
    expect(result.outcome).toBe("rejected");
    expect(result.downloadChunk).toBeUndefined();
    expect(calls).toHaveLength(stale === "retire-after" ? 1 : 0);
  }
  for (const operation of fixture.invalidOperationIds) expect(() => parseBrowserActorActionRequestV1(packet(1, operation))).toThrow();
});

test("a different export or a mutation receipt cannot settle a download read", async () => {
  const { dispatch } = setup();
  const request = parseBrowserActorActionRequestV1(packet(1));
  const response = await dispatch.dispatchAction(request);
  const { downloadChunk, ...actionResult } = response;
  expect(downloadChunk).toBeDefined();
  expect(() => parseBrowserActorActionResultV1({ ...response, mutationCount: 1 })).toThrow();
  expect(() => parseBrowserActorActionResultV1({ ...response, downloadChunk: { operationId: fixture.operationId, bytes: new Array(4097).fill(0) } })).toThrow();
  const mailbox = new BrowserActorActionMailboxV1(() => {});
  const pending = mailbox.takeSegmentedDownloadChunk(request, BigInt(fixture.operationId));
  expect(mailbox.settle(actionResult)).toBe(false);
  expect(mailbox.settle({ ...response, downloadChunk: { operationId: "1", bytes: null } })).toBe(false);
  expect(mailbox.settle(response)).toBe(true);
  expect(await pending).toEqual(Uint8Array.from(fixture.chunks[0]!));
});


test("operation start preserves the exact action owner through the worker wire", async () => {
  const { dispatch } = setup();
  const request = parseBrowserActorActionRequestV1(packet(1));
  const response = await dispatch.dispatchAction(request);
  const { downloadChunk, ...base } = response;
  const started = {operationId: "7", generation: "2"};
  const receipt = {...base, started};
  const ajv = new Ajv({strict:true}); ajv.addSchema(schema);
  expect(ajv.getSchema(schema.$id + "#/definitions/result")!(receipt)).toBe(true);
  expect(parseBrowserActorActionResultV1(receipt).started).toEqual(started);
  expect(browserActorActionOwnerMatchesV1(request, receipt)).toBe(true);
  expect(browserActorActionOwnerMatchesV1(request, {...receipt, scope:{...receipt.scope, documentId:"foreign"}})).toBe(false);
  expect(browserActorActionOwnerMatchesV1(request, {...receipt, actionSequence:request.actionSequence+1})).toBe(false);
  const wire = decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...receipt, clientInstanceId:fixture.clientInstanceId}));
  expect(wire.kind).toBe("browser-actor-action-result");
  if(wire.kind !== "browser-actor-action-result") throw new Error("wrong result");
  expect(wire.started).toEqual(started);
  expect(()=>parseBrowserActorActionResultV1({...receipt, outcome:"rejected", reason:"refused"})).toThrow();
  expect(()=>parseBrowserActorActionResultV1({...receipt, started:{...started,generation:"02"}})).toThrow();
  expect((await dispatch.dispatchAction(request)).outcome).toBe("rejected");
});

async function witnessDispatchFixture() {
 const actionOwner={...fixture.owner,actionSequence:1};const invocation={address:{pluginId:"p",appId:"a",modeId:"edit",windowKindId:"terrain",windowInstanceId:"terrain",actionId:"draw"},arguments:{}};
 const plain=createBrowserActorAppCommandRequestV1(actionOwner as any,invocation as any,{} as any);const make=(negotiated=true)=>{const child={},receiver=new WorkerWitnessReceiversV1(1),pages:any[]=[];let allocated=0;const session={mutationBarrier:new ActorMutationBarrierV1(8),child,pendingUiPatch:null,viewRefresh:null,lease:{fields:()=>({scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain",appId:"a"},package:{pluginId:"p"}}),browserActorCommitWitnessNegotiated:(candidate:object)=>commitWitnessAdmittedV1(fixture.owner.appChannelVersion,negotiated?1:undefined)&&candidate===child,browserActorPickerCustodyNegotiated:()=>false},generation:BigInt(fixture.owner.activationGeneration),windowKeys:new Set(["terrain"]),renderedSurfaceRevisions:new Map([["terrain",3]]),lastActionSequence:0,documentBinding:{},documentBackboneReady:true,coldApplied:{},coldTransfer:null,artifact:{docAbort:{signal:{aborted:true}},artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{losses:0,lastMountedAtMs:null,exhausted:false}},pickerActions:new PickerActionRegistry(() => ({ child, activationGeneration: BigInt(fixture.owner.activationGeneration), closed: false }), () => false),claimedDownloads:new ClaimedDownloadRegistry(),witnessReceivers:()=>{allocated++;return receiver;}};
 const hub={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokeCommandPage:async(_child:any,page:any)=>{pages.push(page);return {status:{tag:"idle"},commandIngress:{kind:4}};}},patches:{driveTurnResult:async(_r:any,_c:any,_a:any,publication:any)=>{publication.frames=1;publication.started={operationId:"7",generation:"2"};return 0;}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){}}} as any;return {dispatch:new ReservationActionDispatch(hub),pages,receiver,session,child,hub,allocated:()=>allocated};};
 const request={...plain,commitWitness:{version:1 as const}};
 return {make, plain, request};
}

test("an admitted action waiting for a patch cannot enter a closed actor", async () => {
  const { make, plain } = await witnessDispatchFixture(), actor = make();
  let release!: () => void;
  (actor.session as any).pendingUiPatch = { settled: new Promise<void>(resolve => { release = resolve; }) };
  const pending = actor.dispatch.dispatchAction(plain);
  actor.session.mutationBarrier.close();
  (actor.session as any).pendingUiPatch = null;
  release();
  expect((await pending).outcome).toBe("rejected");
  expect(actor.pages).toHaveLength(0);
});

test("worker refuses unavailable witness before invoking the guest",async()=>{
 const {make,request}=await witnessDispatchFixture();
 const unsupported=make(false);const refused=await unsupported.dispatch.dispatchAction(request);expect(refused.outcome).toBe("rejected");expect(refused.reason).toBe(`action-refused: ${COMMIT_WITNESS_UNAVAILABLE}`);expect(unsupported.allocated()).toBe(0);expect(unsupported.pages).toHaveLength(0);expect(unsupported.session.lastActionSequence).toBe(0);
});

test("the public reservation admits a command once at single-action capacity", async () => {
  const { make, plain } = await witnessDispatchFixture();
  const actor = make();
  actor.session.mutationBarrier = new ActorMutationBarrierV1(1);
  const reservation = Object.assign(Object.create(DocumentBrowserActorReservation.prototype), {
    hub: { ...actor.hub, actions: actor.dispatch },
  }) as DocumentBrowserActorReservation;
  const result = await reservation.dispatchAction(plain, fixture.clientInstanceId);
  expect(result.outcome).toBe("guest-applied");
  expect(actor.pages.length).toBeGreaterThan(0);
  const pause = actor.session.mutationBarrier.pause()!;
  expect(await pause.wait(new AbortController().signal)).toBe(true);
  pause.release();
});

test("ordinary actor commands expose the operation start without reserving a witness", async () => {
  const { make, plain } = await witnessDispatchFixture();
  const actor = make();
  const result = await actor.dispatch.dispatchAction(plain);
  expect(result.outcome).toBe("guest-applied");
  expect(result.started).toEqual({ operationId: "7", generation: "2" });
  expect(result.commit).toBeNull();
  expect(actor.allocated()).toBe(0);
  expect(actor.pages.length).toBeGreaterThan(0);
  expect(actor.pages.every(page => page.cursor.metadata === 0)).toBe(true);
});

test("worker reserves completion custody only for an explicitly opted-in command", async () => {
  const { make, plain } = await witnessDispatchFixture();
  for (const opted of [false, true]) {
    const actor = make(); let observed: unknown;
    const drive = actor.hub.patches.driveTurnResult;
    actor.hub.patches.driveTurnResult = async (...args: any[]) => { observed = args[3].owner; return drive(...args); };
    const request = opted ? { ...plain, operationCompletion: true as const } : plain;
    expect((await actor.dispatch.dispatchAction(request)).outcome).toBe("guest-applied");
    expect(observed).toEqual(opted ? request : undefined);
  }
});

test("worker emits witness metadata only for the exact negotiated child",async()=>{
 const {make,request}=await witnessDispatchFixture();
 const admitted=make();const result=await admitted.dispatch.dispatchAction(request);expect(result.outcome).toBe("guest-applied");expect(admitted.allocated()).toBe(1);expect(admitted.pages.every(page=>page.cursor.metadata===1)).toBe(true);expect(result.started).toEqual({operationId:"7",generation:"2"});admitted.receiver.close();
 const foreign=make();expect((await foreign.dispatch.dispatchAction({...request,scope:{...request.scope,documentId:"foreign"}})).outcome).toBe("rejected");expect(foreign.allocated()).toBe(0);expect(foreign.pages).toHaveLength(0);
 const queued=make();let release!:()=>void;(queued.session as any).pendingUiPatch={settled:new Promise<void>(resolve=>{release=resolve;})};const pending=queued.dispatch.dispatchAction(request);expect(queued.receiver.has(request,queued.child)).toBe(true);queued.receiver.cancel(request);(queued.session as any).pendingUiPatch=null;release();expect((await pending).outcome).toBe("guest-applied");expect(queued.receiver.has(request,queued.child)).toBe(false);expect(queued.pages.every(page=>page.cursor.metadata===0)).toBe(true);
 const superseded=make();let ready!:()=>void;(superseded.session as any).pendingUiPatch={settled:new Promise<void>(resolve=>{ready=resolve;})};const waiting=superseded.dispatch.dispatchAction(request);expect(superseded.receiver.has(request,superseded.child)).toBe(true);superseded.session.lease.browserActorCommitWitnessNegotiated=()=>false;(superseded.session as any).pendingUiPatch=null;ready();expect((await waiting).outcome).toBe("rejected");expect(superseded.pages).toHaveLength(0);expect(superseded.receiver.has(request,superseded.child)).toBe(false);
 const running=make();let finish!:()=>void;const original=running.hub.lanes.invokeCommandPage;running.hub.lanes.invokeCommandPage=async(...args:any[])=>{await new Promise<void>(resolve=>{finish=resolve;});return original(...args);};const inFlight=running.dispatch.dispatchAction(request);await Promise.resolve();await Promise.resolve();expect(running.receiver.has(request,running.child)).toBe(true);running.receiver.cancel(request);finish();expect((await inFlight).outcome).toBe("guest-applied");expect(running.receiver.has(request,running.child)).toBe(false);expect(running.receiver.retirementIdentity(request,running.child)).toEqual({birth:{operationId:"7",generation:"2"},token:null});
 const refreshFault=make();(refreshFault.session.artifact as any).docAbort={signal:{aborted:true}};refreshFault.hub.surfaces.refreshDocumentSurfaces=async()=>{throw Error("refresh failed");};expect((await refreshFault.dispatch.dispatchAction(request)).outcome).toBe("rejected");expect(refreshFault.receiver.retirementIdentity(request,refreshFault.child)).toEqual({birth:{operationId:"7",generation:"2"},token:null});
 const effectFault=make();(effectFault.session.artifact as any).docAbort={signal:{aborted:true}};effectFault.hub.patches.driveTurnResult=async(_r:any,_c:any,_a:any,publication:any)=>{publication.started={operationId:"7",generation:"2"};throw Error("effect failed");};expect((await effectFault.dispatch.dispatchAction(request)).outcome).toBe("rejected");expect(effectFault.receiver.retirementIdentity(request,effectFault.child)).toEqual({birth:{operationId:"7",generation:"2"},token:null});
});
