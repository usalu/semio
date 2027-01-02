import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { createSignedOriginalMediaExchange } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/signed-original-media-exchange.ts";
import { KernelOriginalBootstrapStock, RootOriginalBootstrapOwner } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { ReservationActionDispatch } from "../🟦️.ts";
import { SignedOriginalMediaOwner } from "../../📥️original-media/🟦️.ts";
import { SignedOriginalMediaTransfer } from "../../📥️original-media/crossing.ts";
import { PaidTerminalReplay } from "../../📥️original-media/💼️paid-replay/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import { parseSignedOriginalMediaLoan, BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import source from "../../📥️original-media/🧬️schema/🧫️fixture.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const issued = parseSignedOriginalMediaLoan(source, source.loan.documentId);

test("a retired editor loan cannot be reissued by changing its extent", () => {
  const child = {};
  const media = new SignedOriginalMediaOwner(issued.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
  media.register(issued, 4);
  media.open(issued);
  media.retire();
  expect(() => media.register(issued, 5)).toThrow("loan-reused");
  expect(() => media.register({ ...issued, maximumFileBytes: issued.maximumFileBytes + 1 }, 5)).toThrow("loan-reused");
  expect(() => media.register({ ...issued, loan: { ...issued.loan, operationId: "0000000000000003" } }, 5)).not.toThrow();
});

test("an encoded result can be delivered again without repeating a guest mutation or publishing twice", async () => {
  const grant = { maximumItems: 40, maximumCopyBytes: 20_000_000, maximumCapacityBytes: 6_000_000, maximumReleaseBytes: 6_000_000, maximumDepth: 4 };
  const resources = { grant, fuel: 40, maximumElapsedUs: 1_000_000n };
  const stock = new KernelOriginalBootstrapStock({ version: 1, stock: { grant: { ...grant, maximumItems: 80, maximumCopyBytes: 40_000_000, maximumCapacityBytes: 12_000_000, maximumReleaseBytes: 12_000_000 }, fuel: 80, maximumElapsedUs: 1_000_000n }, operation: resources });
  const child = {};
  const media = new SignedOriginalMediaOwner(issued.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
  media.register(issued, 4);
  const slot = new PaidTerminalReplay(new RootOriginalBootstrapOwner(stock), () => true);
  const { clientInstanceId } = fixture;
  const owner = { ...fixture.owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, instanceId: 0, scope: { ...fixture.owner.scope, documentId: issued.loan.documentId } } as const;
  const phases: string[] = [];
  const turn = (phase: string, pageIndex: number | null) => {
    phases.push(phase);
    return { kind: 0, originalMediaAck: { loan: issued.loan, owner: 0n, seq: 4n, kind: issued.kind, extent: 1, phase, pageIndex, result: "accepted" } };
  };
  const dispatcher = new ReservationActionDispatch({
    session: {
      child, abort: new AbortController(), documentBindingGeneration: 1n,
      originalMediaTransfer: new SignedOriginalMediaTransfer(media), mutationBarrier: new ActorMutationBarrierV1(8),
      pendingUiPatch: null, viewRefresh: null, lastActionSequence: 0, generation: BigInt(owner.activationGeneration),
      lease: { fields: () => ({ scope: owner.scope, surface: { surfaceId: owner.verifiedSurfaceId, windowKindId: "terrain" } }) },
      renderedSurfaceRevisions: new Map([["terrain", owner.surfaceRevision]]), documentBinding: {}, documentBackboneReady: true,
      coldApplied: {}, coldTransfer: null, artifact: { openClientInstanceId: clientInstanceId, artifactBootstrap: null, artifactRebootstrapRequired: false, requiredTailFrontier: null },
    },
    backbone: { assertDocumentOwnerCurrent() {} },
    lanes: {
      enqueueTurn: (work: () => Promise<unknown>) => work(),
      invokePoll: async (_child: object, events: { val: { control: { tag: string } } }[]) => turn(events[0]!.val.control.tag, null),
      invokeCommandPage: async (_child: object, page: { cursor: { pageIndex: number } }) => turn("page", page.cursor.pageIndex),
    },
    patches: { driveTurnResult: async (value: ReturnType<typeof turn>, _child: object, _current: unknown, _publication: unknown, _reply: unknown, observe: (v: unknown) => void) => {
      observe(value);
      return value.originalMediaAck.phase === "complete" ? 1 : 0;
    } },
    surfaces: { refreshDocumentSurfaces: async () => {} },
  } as never);
  const publications: number[] = [];
  const failures: unknown[] = [];
  let terminal = "";
  const mailbox: BrowserActorActionMailboxV1 = new BrowserActorActionMailboxV1(request => {
    void (async () => {
      const decoded = decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({ ...request, clientInstanceId }));
      if (decoded.kind !== "browser-actor-action") throw Error("wrong request");
      const { clientInstanceId: client, ...action } = decoded;
      const complete = action.payload.kind === "original-media" && action.payload.frame.phase === "complete";
      if (complete) {
        terminal = String(action.actionSequence);
        await slot.reserve(terminal, child);
      }
      const result = await dispatcher.dispatchAction(action, client);
      if (complete) {
        await slot.commit(terminal, child, result);
        await expect(slot.read("other", child)).rejects.toThrow();
        await expect(slot.settle("other", child)).rejects.toThrow();
        expect(await slot.read(terminal, child)).toEqual({ mutationCount: 1, hostEffects: [], historyPatches: [] });
      }
      const reply = decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...result, ...(complete ? await slot.read(terminal, child) : {}), clientInstanceId }));
      if (reply.kind !== "browser-actor-action-result") throw Error("wrong reply");
      const { clientInstanceId: target, ...body } = reply;
      expect(target).toBe(client);
      expect(mailbox.settle(body)).toBe(true);
      expect(mailbox.settle(body)).toBe(false);
    })().catch(error => { failures.push(error); mailbox.close(String(error)); });
  });
  const exchange = createSignedOriginalMediaExchange(issued, {
    active: () => true, current: () => true, dispatch: payload => mailbox.crossOriginalMedia(owner, payload),
    publish: async result => {
      publications.push(result.mutationCount);
      if (result.originalMediaReceipt?.phase === "complete") await slot.settle(String(result.actionSequence), child);
      return "applied";
    },
  });
  await exchange.cross({ kind: "begin", loan: issued.loan, name: "a.png", mediaType: "image/png", byteLength: 1 }, undefined, () => true);
  await exchange.cross({ kind: "page", loan: issued.loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
  const last = { kind: "complete", loan: issued.loan } as const;
  await exchange.cross(last, undefined, () => true);
  await expect(exchange.cross(last, undefined, () => true)).rejects.toThrow("closed");
  await expect(slot.read(terminal, child)).rejects.toThrow();
  expect(slot.status(terminal, child)).toBe("settled");
  expect(failures).toEqual([]);
  expect(stock.liveSources).toBe(0);
  expect(phases).toEqual(["begin", "page", "complete"]);
  const db = new Database(":memory:");
  try {
    expect(db.query("SELECT COUNT(*) AS count, SUM(value) AS mutations FROM json_each(?)").get(JSON.stringify(publications))).toEqual({ count: 3, mutations: 1 });
  } finally { db.close(); }
});
