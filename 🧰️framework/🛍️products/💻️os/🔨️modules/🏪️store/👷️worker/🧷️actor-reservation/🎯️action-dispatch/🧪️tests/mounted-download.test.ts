import retainedFixture from "../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️retained-byte-range.json";
import { ReservationTurnEffects } from "../../📤️turn-effects/🟦️.ts";
import { OperationCompletionRegistry } from "../../📤️turn-effects/operation-completions.ts";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, type BrowserActorClaimedDownloadOfferV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import type { BrowserActorActionRequestV1, BrowserActorMountedDownloadActionV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { ReservationActionDispatch } from "../🟦️.ts";
import { ClaimedDownloadRegistry } from "../../📤️turn-effects/download-claims.ts";
import { ReservationSession } from "../../🗃️state/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json" with { type: "json" };

const fixtureOwner = { ...fixture.owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } as const;

test("the mailbox only accepts the current actor's exact mounted download receipt", async () => {
  let request!: BrowserActorActionRequestV1;
  const mailbox = new BrowserActorActionMailboxV1(value => { request = value; });
  const control = { action: "read", operationId: "91", generation: "0", offset: "0", length: 0 } as const;
  const result = mailbox.mountedDownloadStep(fixtureOwner, control);
  const { payload, ...owner } = request;
  expect(payload).toEqual({ kind: "mounted-download", ...control });
  const receipt = { ...control, chunk: { offset: "0", bytes: [65, 66], outputClosed: false }, acknowledged: false, sourceClosed: false };
  const response = { ...owner, kind: "browser-actor-action-result", outcome: "guest-applied", commit: null, mutationCount: 0, hostEffects: [], historyPatches: [], mountedDownloadReceipt: receipt };
  const ajv = new Ajv({ strict: true });
  ajv.addSchema(schema);
  const validate = ajv.getSchema(schema.$id + "#/definitions/result")!;
  expect(validate(response)).toBe(true);
  expect(validate({ ...response, mountedDownloadReceipt: { ...receipt, acknowledged: true } })).toBe(false);
  expect(mailbox.settle({ ...response, activationGeneration: "991" })).toBe(false);
  expect(mailbox.settle({ ...response, mountedDownloadReceipt: { ...receipt, generation: "1" } })).toBe(false);
  expect(mailbox.settle({ ...response, mountedDownloadReceipt: { ...receipt, offset: "1", chunk: { ...receipt.chunk, offset: "1" } } })).toBe(false);
  expect(mailbox.settle({ ...response, mountedDownloadReceipt: { ...receipt, action: "acknowledge", chunk: null, length: 2, acknowledged: true } })).toBe(false);
  expect(mailbox.settle(response)).toBe(true);
  expect(await result).toEqual(receipt);
  expect(mailbox.settle(response)).toBe(false);
  mailbox.close("test finished");
});

test("the Store drives retained native read, paid acknowledge and close for the exact published handle", async () => {
  const { owner } = fixture;
  const child = {};
  const lease = {
    fields: () => ({ scope: owner.scope, surface: { surfaceId: owner.verifiedSurfaceId, windowKindId: "terrain" } }),
    renderSurfaces: () => ({ windows: [{ key: "terrain" }], panels: [] }),
    assertBrowserActorCurrent: () => {},
  };
  const session = new ReservationSession({ browserActorViewState: null } as never, lease as never, {} as never, () => {}, () => BigInt(owner.activationGeneration));
  session.child = child as never;
  session.renderedSurfaceRevisions.set("terrain", owner.surfaceRevision);
  session.claimedDownloads.publish(child, 91n, 0n, { filename:"geometry.ifc", mimeType:"application/ifc", data:"91", encoding:"semio-claimed-handle-v1:0:2", maximumBytes:2 });
  const events: Array<Record<string, unknown>> = [];
  let pending: Record<string, unknown> | undefined;
  let retirement = 0;
  const hub = {
    session, backbone:{ assertDocumentOwnerCurrent() {} }, retirement:{ close() { retirement++; } },
    lanes: {
      enqueueTurn: async (run: () => unknown) => run(),
      invokePoll: async (observed: object, inbound: Array<{tag:string;val:Record<string,unknown>}>) => {
        expect(observed).toBe(child);
        if (inbound.length) {
          expect(inbound[0]?.tag).toBe("mounted-download-control");
          pending = inbound[0]!.val;
          events.push(pending);
          return {kind:0};
        }
        const control = pending!;
        const read = control.action === "read";
        pending = undefined;
        return {kind:0, mountedDownloadAck:{tag:"some",val:{
          ...control, chunk: read ? {tag:"some", val:{offset:"0",bytes:{tag:"some",val:Uint8Array.of(65,66)},outputClosed:true}} : {tag:"none"},
          acknowledged:control.action === "acknowledge", sourceClosed:control.action === "close",
        }}};
      },
    },
    patches:{ reconcileUiPatches: async (ingress:unknown,_child:object,_current:unknown,_pub:unknown,_reply:unknown,observe:(value:unknown)=>void) => { observe(ingress); } },
  };
  const dispatcher = new ReservationActionDispatch(hub as never);
  const mailbox: BrowserActorActionMailboxV1 = new BrowserActorActionMailboxV1(request => {
    void dispatcher.dispatchAction(request).then(result => { expect(mailbox.settle(result)).toBe(true); }).catch(error => mailbox.close(String(error)));
  });
  const step = (action: BrowserActorMountedDownloadActionV1, offset: string, length: number, operationId = "91") => mailbox.mountedDownloadStep({ ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION }, {action,offset,length,operationId,generation:"0"});
  await expect(step("read","0",0,"92")).rejects.toThrow("claimed-download-foreign-source");
  expect(events).toHaveLength(0);
  expect((await step("read","0",0)).chunk).toEqual({offset:"0",bytes:[65,66],outputClosed:true});
  expect((await step("acknowledge","0",2)).acknowledged).toBe(true);
  expect((await step("close","2",0)).sourceClosed).toBe(true);
  await expect(step("read","0",0)).rejects.toThrow("claimed-download-foreign-source");
  expect(events.map(event => [event.action,event.instance,event.activationGeneration])).toEqual([["read",0,session.generation],["acknowledge",0,session.generation],["close",0,session.generation]]);
  expect(retirement).toBe(0);
  session.claimedDownloads.publish(child, 92n, 0n, { filename:"geometry.ifc", mimeType:"application/ifc", data:"92", encoding:"semio-claimed-handle-v1:0:2", maximumBytes:2 });
  session.abort.abort();
  expect(() => session.claimedDownloads.require(child, { operationId: "92", generation: "0", action: "read", offset: "0", length: 0 })).toThrow("claimed-download-foreign-source");
  mailbox.close("test finished");
});

test("a late offer crosses worker wire once after the exact original action reply", async () => {
  const { clientInstanceId, claimedDownload } = fixture;
  const owner = fixtureOwner;
  const { operationId, generation, filename, mimeType, maximumBytes } = claimedDownload;
  const started = { operationId, generation };
  const descriptor = { filename, mimeType, maximumBytes, data: operationId, encoding: "semio-claimed-handle-v1:0:2" };
  const child = {}, registry = new ClaimedDownloadRegistry();
  let request!: BrowserActorActionRequestV1;
  const mailbox = new BrowserActorActionMailboxV1(value => { request = value; });
  try {
    const waiting = mailbox.dispatchIntent(owner, "terrain", { surface: "terrain", revision: owner.surfaceRevision, node: 1, action: { version: 1 }, seq: 1n } as Parameters<BrowserActorActionMailboxV1["dispatchIntent"]>[2]);
    const action = { ...owner, actionSequence: request.actionSequence };
    const reply = { ...action, kind: "browser-actor-action-result", outcome: "guest-applied", mutationCount: 0, commit: null, hostEffects: [], historyPatches: [], started } as const;
    registry.started(child, action, started);
    expect(() => registry.late({}, 91n, 0n, descriptor)).toThrow("foreign-operation");
    expect(() => registry.late(child, 91n, 1n, descriptor)).toThrow("foreign-operation");
    expect(registry.late(child, 91n, 0n, descriptor)).toBeUndefined();
    expect(() => registry.require(child, { ...started, offset: "0", action: "read", length: 0 })).toThrow("foreign-source");
    expect(registry.markPosted(child, { ...reply, surfaceRevision: owner.surfaceRevision + 1 })).toBeUndefined();
    expect(mailbox.settle(reply)).toBe(true);
    const offer = registry.markPosted(child, reply)!;
    const ajv = new Ajv({ strict: true });
    ajv.addSchema(schema);
    const validate = ajv.getSchema(schema.$id + "#/definitions/claimedDownloadOffer")!;
    expect(validate(offer)).toBe(true);
    expect(validate({ ...offer, maximumBytes: 65537 })).toBe(false);
    expect(validate({ ...offer, hostEffects: [] })).toBe(false);
    const message = decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...offer, clientInstanceId }));
    if (message.kind !== "browser-actor-claimed-download-offer") throw Error("wrong worker response");
    expect(message.clientInstanceId).toBe(clientInstanceId);
    const { clientInstanceId: _client, ...received } = message;
    expect(received).toEqual(offer);
    expect(mailbox.acceptClaimedDownload({ ...received, started: { ...started, operationId: "92" } })).toBe(false);
    expect(mailbox.acceptClaimedDownload({ ...received, verifiedSurfaceId: "foreign" })).toBe(false);
    expect(mailbox.acceptClaimedDownload(received)).toBe(true);
    const delivered: BrowserActorClaimedDownloadOfferV1[] = [];
    mailbox.watchClaimedDownload(await waiting, value => delivered.push(value));
    expect(delivered).toEqual([offer]);
    expect(mailbox.acceptClaimedDownload(received)).toBe(false);
    expect(registry.markPosted(child, reply)).toBeUndefined();
    expect(registry.late(child, 91n, 0n, descriptor)).toBeUndefined();
    expect(() => registry.require(child, { ...started, offset: "0", action: "read", length: 0 })).not.toThrow();
    mailbox.close("test finished");
    expect(mailbox.acceptClaimedDownload(received)).toBe(false);
  } finally { mailbox.close("test finished"); }
});

test("a typed retained terminal crosses the signed wire once without issuing a guest byte claim", async () => {
  const { clientInstanceId } = fixture;
  const owner = fixtureOwner;
  const child = {}, operationCompletions = new OperationCompletionRegistry(), claimedDownloads = new ClaimedDownloadRegistry();
  const offers: BrowserActorClaimedDownloadOfferV1[] = [];
  const session = {
    child, operationCompletions, claimedDownloads, localEffectTail: Promise.resolve(), localEffectFailure: null,
    postClaimedDownloadOffer(_child: object, offer?: BrowserActorClaimedDownloadOfferV1) {
      expect(_child).toBe(child);
      if (offer !== undefined) offers.push(offer);
    },
  };
  const effects = new ReservationTurnEffects({ session } as never);
  let request!: BrowserActorActionRequestV1;
  const mailbox = new BrowserActorActionMailboxV1(value => { request = value; });
  try {
    const waiting = mailbox.dispatchIntent(owner, "terrain", { surface: "terrain", revision: owner.surfaceRevision, node: 1, action: { version: 1 }, seq: 1n } as Parameters<BrowserActorActionMailboxV1["dispatchIntent"]>[2]);
    const action = { ...owner, actionSequence: request.actionSequence };
    const started = { operationId: "91", generation: "0" };
    operationCompletions.started(child, action, started);
    claimedDownloads.started(child, action, started);
    const held = operationCompletions.captureDocumentRead(child, 91n, 0n)!;
    const data = JSON.stringify(retainedFixture.plan);
    const body = Buffer.from(JSON.stringify(["block.sbrep", "application/octet-stream", retainedFixture.encoding, data]));
    const header = Buffer.alloc(30);
    header.writeBigUInt64LE(91n, 4);
    header.writeUInt32LE(5, 20);
    header[24] = 1;
    header[25] = 9;
    header.writeUInt32LE(body.length, 26);
    const payload = Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, body]);
    const turn = { status: { tag: "idle" }, effects: [{ tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload } }] };
    await expect(effects.routeTurnEffects(turn, "ordinary", undefined, { child: {} as never, assertCurrent() {} })).rejects.toThrow("foreign-source");
    expect(held.active()).toBe(true);
    const routed = await effects.routeTurnEffects(turn, "ordinary", undefined, { child: child as never, assertCurrent() {} });
    expect(routed.acknowledgements).toHaveLength(1);
    expect(routed.hostEffects).toEqual([]);
    expect(held.active()).toBe(false);
    expect(offers).toEqual([]);
    const done = { ...action, kind: "browser-actor-action-result", outcome: "guest-applied", mutationCount: 0, commit: null, hostEffects: [], historyPatches: [], started } as const;
    expect(mailbox.settle(done)).toBe(true);
    const offer = claimedDownloads.markPosted(child, done)!;
    const ajv = new Ajv({ strict: true });
    ajv.addSchema(schema);
    const validate = ajv.getSchema(schema.$id + "#/definitions/claimedDownloadOffer")!;
    expect(validate(offer)).toBe(true);
    expect(validate({ ...offer, maximumBytes: 1 })).toBe(false);
    const reply = decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...offer, clientInstanceId }));
    if (reply.kind !== "browser-actor-claimed-download-offer") throw Error("wrong worker response");
    const { clientInstanceId: _client, ...received } = reply;
    expect(mailbox.acceptClaimedDownload(received)).toBe(true);
    mailbox.watchClaimedDownload(await waiting, offer => offers.push(offer));
    expect(offer.retainedByteRangePlan).toBe(data);
    expect(offers).toEqual([offer]);
    expect(mailbox.acceptClaimedDownload(received)).toBe(false);
    expect(() => claimedDownloads.require(child, { ...started, offset: "0", action: "read", length: 0 })).toThrow("foreign-source");
  } finally { mailbox.close("test finished"); }
});


test("a natural media operation is not a mounted claim without an exact posted action birth", async () => {
  const law=await Bun.file(new URL("./media-no-claim.json",import.meta.url)).json();
  const shape=await Bun.file(new URL("./media-no-claim.schema.json",import.meta.url)).json();
  expect(new Ajv().compile(shape)(law)).toBe(true);
  const registry=new ClaimedDownloadRegistry(),child={};
  const source={operationId:law.operationId,generation:law.generation,offset:"0"};
  const descriptor={filename:"model.ifc",mimeType:"application/ifc",data:law.operationId,encoding:"semio-claimed-handle-v1:2:1",maximumBytes:1};
  const refused=()=>{for(const row of law.actions)expect(()=>registry.require(child,{...source,action:row.action,length:row.length})).toThrow("claimed-download-foreign-source");};
  refused();
  expect(()=>registry.late(child,BigInt(law.operationId),BigInt(law.generation),descriptor)).toThrow("claimed-download-foreign-operation");
  registry.started(child,{...fixtureOwner,actionSequence:1},{operationId:"91",generation:"0"});
  refused();
  registry.started(child,{...fixtureOwner,actionSequence:2},{operationId:law.operationId,generation:law.generation});
  expect(registry.late(child,BigInt(law.operationId),BigInt(law.generation),descriptor)).toBeUndefined();
  refused();
  registry.close();
});
