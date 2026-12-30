/** 🧪️ A disposable guest loads exact durable bytes before its proof can be used. */
import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { join } from "node:path";
import fixture from "./successor-replay-race.json";

const owner = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/📦️archive-proof/🟦️.ts");
const archive = encodeDocumentArchiveBytes({ parent_pack: fixture.first, parent_spr: fixture.second, members: [] });
const frames = [Uint8Array.from(fixture.first), Uint8Array.from(fixture.second)];
const inspectionOperation = 0;

function handle(order: string[], document = fixture.document) {
  return {
    createApp: async (app: string) => (order.push("create " + app), 7),
    destroyApp: async (instance: number) => { order.push("destroy " + instance); },
    inspectAppDocumentArchive: async (instance: number, exact: Parameters<typeof encodeDocumentArchiveBytes>[0]) => {
      expect(encodeDocumentArchiveBytes(exact)).toEqual(archive);
      order.push("strict " + instance);
      return inspectionOperation;
    },
    readAppDocumentIdentity: async (instance: number) => (order.push("owner " + instance), { parent_document_id: document }),
    readAppDocumentReplayCoverage: async (instance: number, exactDocument: string, operation: number, exactFrames: readonly Uint8Array[], _signal?: AbortSignal, progress?: (completed: number, total: number | null) => void) => {
      expect(exactDocument).toBe(fixture.document);
      expect(operation).toBe(inspectionOperation);
      expect(exactFrames).toEqual(frames);
      order.push("prove " + instance);
      progress?.(2, 2);
      return [1];
    },
  };
}

function proofTask(controller = new AbortController()) {
  return { signal: controller.signal, cancel: () => controller.abort(), progress: () => {}, finish: () => {} };
}

async function archiveEntry(plugin: ReturnType<typeof handle>) {
  const { GuestUnwrittenEditsV1 } = await import(join(owner, "../../🟦️.ts"));
  const unwritten = new GuestUnwrittenEditsV1();
  unwritten.sent(frames[0], ["first"]);
  unwritten.sent(frames[1], ["second"]);
  return { plugin, session: { app: { id: "editor" }, instanceId: 1 }, documentId: fixture.document, heldArchive: archive, unwritten };
}

test("uses a freshly and strictly loaded instance with the exact durable archive and source identity", async () => {
  const { inspectGuestRecoveryArchiveV1 } = await import(owner);
  const order: string[] = [];
  const result = await inspectGuestRecoveryArchiveV1(await archiveEntry(handle(order)), "exact-proof", archive, true, () => true, () => proofTask());
  expect(result).toEqual(["second"]);
  expect(order).toEqual(["create editor", "strict 7", "owner 7", "prove 7", "destroy 7"]);
});

test("retires the fresh guest if its identity differs or its owner is cancelled before verification", async () => {
  const { inspectGuestRecoveryArchiveV1 } = await import(owner);
  const order: string[] = [];
  expect(await inspectGuestRecoveryArchiveV1(await archiveEntry(handle(order, "twin")), "wrong-owner", archive, true, () => true, () => proofTask())).toEqual([]);
  expect(order).toEqual(["create editor", "strict 7", "owner 7", "destroy 7"]);
  const abort = new AbortController();
  const next = handle(order);
  const create = next.createApp;
  next.createApp = async (app: string) => { const instance = await create(app); abort.abort(); return instance; };
  expect(await inspectGuestRecoveryArchiveV1(await archiveEntry(next), "cancelled-owner", archive, true, () => true, () => proofTask(abort))).toEqual([]);
  expect(order.slice(-2)).toEqual(["create editor", "destroy 7"]);
});

test("replay and follower proof share one strict guest, and a retired session cannot claim its result", async () => {
  const { inspectGuestRecoveryArchiveV1, cancelGuestArchiveProofV1 } = await import(owner);
  const { GuestUnwrittenEditsV1, guestEditReplaysV1 } = await import(join(owner, "../../🟦️.ts"));
  const order: string[] = [], replayKey = "proof-fixture";
  const unwritten = new GuestUnwrittenEditsV1();
  unwritten.sent(frames[0], ["first"]);
  unwritten.sent(frames[1], ["second"]);
  guestEditReplaysV1.keep(replayKey, frames);
  guestEditReplaysV1.deliver(replayKey, () => {});
  const entry = { plugin: handle(order), session: { app: { id: "editor" }, instanceId: 1 }, documentId: fixture.document, heldArchive: archive, unwritten };
  const progress: [number, number | null][] = [];
  let finished = 0;
  const task = () => ({
    ...proofTask(),
    progress: (completed: number, total: number | null) => progress.push([completed, total]),
    finish: () => { finished++; },
  });
  expect(await inspectGuestRecoveryArchiveV1(entry, replayKey, archive, true, () => true, task)).toEqual(["second"]);
  expect(progress).toEqual([[2, 2], [2, 2]]);
  expect(finished).toBe(1);
  expect(guestEditReplaysV1.edits(replayKey)).toEqual([frames[0]]);
  expect(order).toEqual(["create editor", "strict 7", "owner 7", "prove 7", "prove 7", "destroy 7"]);
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<number[]>();
  entry.plugin.readAppDocumentReplayCoverage = async () => { started.resolve(); return await finish.promise; };
  const racing = inspectGuestRecoveryArchiveV1(entry, replayKey, archive, true, () => true, task);
  await started.promise;
  cancelGuestArchiveProofV1(entry);
  finish.resolve([0]);
  expect(await racing).toEqual([]);
  expect(finished).toBe(2);
  expect(guestEditReplaysV1.edits(replayKey)).toEqual([frames[0]]);
  expect(order.at(-1)).toBe("destroy 7");
});

test("the real held event inspects only the current writer archive and retains unproved frames", async () => {
  const { guestEditReplaysV1 } = await import(join(owner, "../../🟦️.ts"));
  const events = join(owner, "../../../🧵️backbone-worker/📬️document-event-messages/🟦️.ts");
  const { handleDocumentEventMessage } = await import(events);
  const key = "writer-proof-fixture", order: string[] = [];
  guestEditReplaysV1.keep(key, frames);
  guestEditReplaysV1.deliver(key, () => {});
  const entry = {
    plugin: handle(order, key), session: { pluginId: "raster", app: { id: "editor" }, instanceId: 1 },
    documentId: key, clientInstanceId: "writer", persistenceBindings: [],
    persistence: { held: () => { order.push("held"); } },
  };
  entry.plugin.readAppDocumentReplayCoverage = async () => [1];
  const finished = Promise.withResolvers<void>();
  const input = {
    openDocumentSessionsRef: { current: new Map([[key, entry]]) }, uiLocaleRef: { current: "en" },
    core: { documentTransferRef: { current: { trackDocumentTransfer: () => ({
      signal: new AbortController().signal, progress: () => {}, finish: () => finished.resolve(),
    }) } } },
  };
  const publish = (clientInstanceId: string) => handleDocumentEventMessage({
    ...input, message: { kind: "event", documentId: key, clientInstanceId, event: { kind: "documentArchiveHeld", archive } },
  });
  publish("former-writer");
  expect(order).toEqual([]);
  publish("writer");
  await finished.promise;
  expect(order).toEqual(["held", "create editor", "strict 7", "owner 7", "destroy 7"]);
  expect(guestEditReplaysV1.edits(key)).toEqual([frames[0]]);
});

test("a queued follower readback claims only proved local identities and only when its receipt requests proof", async () => {
  const { GuestUnwrittenEditsV1 } = await import(join(owner, "../../🟦️.ts"));
  const events = join(owner, "../../../🧵️backbone-worker/📬️document-event-messages/🟦️.ts");
  const { handleDocumentEventMessage } = await import(events);
  const key = "follower-proof-fixture";
  for (const needsProof of [false, true]) {
    const order: string[] = [];
    const unwritten = new GuestUnwrittenEditsV1();
    unwritten.sent(frames[0], ["first"]);
    unwritten.sent(frames[1], ["second"]);
    const plugin = handle(order, key);
    plugin.readAppDocumentReplayCoverage = async (_instance, document, operation, exactFrames) => {
      expect(document).toBe(key);
      expect(operation).toBe(inspectionOperation);
      expect(exactFrames).toEqual(frames);
      return [1];
    };
    const entry = {
      plugin, session: { pluginId: "raster", instanceId: 1, app: { id: "editor", label: "Raster" } },
      documentId: key, clientInstanceId: "follower", persistenceBindings: [], unwritten,
      persistence: { writable: false },
      readBack: { archive: async () => (order.push("applied"), "held") },
    };
    const receipt = Promise.withResolvers<readonly [string, readonly string[] | undefined]>();
    const core = {
      sessionRef: { current: null }, localDocumentOwnerRegistry: { acquire: () => ({}) }, localSourceRevisions: { acquire: () => null },
      documents: { takesLoadedArchiveV1: () => false },
      documentTransferRef: { current: { trackDocumentTransfer: () => ({
        signal: new AbortController().signal, progress: () => {}, finish: () => {},
      }) } },
    };
    handleDocumentEventMessage({
      core, openDocumentSessionsRef: { current: new Map([[key, entry]]) }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "native" },
      documentArchivePorts: () => ({}), rebootstrapDiscardedSessionsRef: { current: new Map() }, setBootstrapUiByDocument: () => {},
      archiveApplicationReceipt: (status: string, ids?: readonly string[]) => receipt.resolve([status, ids]),
      message: { kind: "event", documentId: key, clientInstanceId: "follower", archiveReceiptId: 1, ...(needsProof ? { archiveNeedsEditProof: true } : {}),
        event: { kind: "documentArchiveReplaced", archive } },
    });
    expect(await receipt.promise).toEqual(["applied", needsProof ? ["second"] : undefined]);
    expect(order).toEqual(needsProof ? ["applied", "create editor", "strict 7", "owner 7", "destroy 7"] : ["applied"]);
    expect(unwritten.messages()).toEqual(frames);
  }
});
