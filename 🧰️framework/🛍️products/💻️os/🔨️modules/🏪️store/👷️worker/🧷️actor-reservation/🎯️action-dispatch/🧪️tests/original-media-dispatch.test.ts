import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parseBrowserActorActionRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { decodeBrowserActorHostEffectsV1, encodeBrowserActorHostEffectV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { encodePackValue } from "@semio-tech/framework/packs";
import { DOCUMENT_ACTOR_RECOVERY_FRESH_V1 } from "../../../🚑️actor-recovery/🟦️.ts";
import { ReservationActionDispatch } from "../🟦️.ts";
import { ReservationTurnEffects } from "../../📤️turn-effects/🟦️.ts";
import { ClaimedDownloadRegistry } from "../../📤️turn-effects/download-claims.ts";
import { ReservationUiPatches } from "../../🩹️ui-patch-reconciliation/🟦️.ts";
import type { BrowserActorActionPublication } from "../../../🧩️actor-wire-helpers/🟦️.ts";
import { ReservationPollLanes } from "../../🛤️poll-lanes/🟦️.ts";
import { SignedOriginalMediaOwner } from "../../📥️original-media/🟦️.ts";
import { SignedOriginalMediaTransfer } from "../../📥️original-media/crossing.ts";
import { PickerActionRegistry } from "../../📥️original-media/action-owner.ts";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json" with { type: "json" };
import type { SignedOriginalMediaInput, SignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";

test("signed mounted metadata accepts logical generation zero and canonical action lengths", () => {
  const ajv = new Ajv({ strict: true });
  ajv.addSchema(schema);
  const validate = ajv.getSchema(schema.$id + "#/definitions/request")!;
  for (const [action, length, accepted] of [
    ["read", 0, true], ["read", 1, false],
    ["acknowledge", 4096, true], ["acknowledge", 0, false], ["acknowledge", 4097, false],
    ["close", 0, true], ["close", 1, false], ["cancel", 0, true], ["cancel", 1, false],
  ] as const) {
    const message = { ...fixture.owner, actionSequence: 1, kind: "browser-actor-action", payload: { kind: "mounted-download", operationId: "91", generation: "0", offset: "0", length, action } };
    expect(validate(message)).toBe(accepted);
    if (accepted) expect(parseBrowserActorActionRequestV1(message).payload).toEqual(message.payload);
    else expect(() => parseBrowserActorActionRequestV1(message)).toThrow();
  }
});

test("the signed Store delivers claimed geometry while the operation is still pending", async () => {
  const child = {} as never;
  const makeEffects = () => new ReservationTurnEffects({ session: { child, claimedDownloads: new ClaimedDownloadRegistry(), localEffectTail: Promise.resolve(), localEffectFailure: null } } as never);
  const effects = makeEffects();
  const source = { child, assertCurrent: () => {} };
  const marker = new TextEncoder().encode("semio.typed-operation-page.v1\0");
  const metadata = new TextEncoder().encode(JSON.stringify(["geometry.ifc", "application/ifc", "semio-claimed-handle-v1", 2048]));
  const payload = new Uint8Array(marker.byteLength + 30 + metadata.byteLength);
  const header = new DataView(payload.buffer, marker.byteLength, 30);
  header.setBigUint64(4, 91n, true);
  header.setBigUint64(12, 4n, true);
  header.setUint8(25, 9);
  header.setUint32(26, metadata.byteLength, true);
  payload.set(marker);
  payload.set(metadata, marker.byteLength + 30);
  const value = { status: { tag: "more-work" }, effects: [{ tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload } }] };
  const commandPublication = (): BrowserActorActionPublication => ({ kind: "app-command", sequence: 1, frames: 1, started: { operationId: "91", generation: "4" }, commit: null, refusals: [], hostEffects: [], historyPatches: [] });
  const publication = commandPublication();
  const routed = await effects.routeTurnEffects(value, publication, undefined, source);
  expect(routed.acknowledgements).toHaveLength(1);
  expect(decodeBrowserActorHostEffectsV1(routed.hostEffects)).toEqual([{ downloadMediaExport: { filename: "geometry.ifc", mimeType: "application/ifc", data: "91", encoding: "semio-claimed-handle-v1:4:2048" } }]);
  expect(publication.commit).toBeNull();
  const duplicate = await effects.routeTurnEffects(value, publication, undefined, source);
  expect(duplicate.hostEffects).toEqual([]);
  expect(duplicate.acknowledgements).toEqual(routed.acknowledgements);

  const ingress: unknown[] = [];
  const patches = new ReservationUiPatches({
    session: { lifetime: {} }, effects: makeEffects(),
    lanes: {
      driveSpawnedJobs: async (_child: unknown, jobs: unknown[]) => { expect(jobs).toEqual([]); return []; },
      invokePoll: async (_child: unknown, events: unknown[]) => { ingress.push(...events); return { status: { tag: "more-work" } }; },
    },
    surfaces: { publishMountedIfReady() {} },
  } as never);
  patches.captureUiPatch = () => null;
  const pendingCommand = commandPublication();
  expect(await patches.driveTurnResult(value, child, () => {}, pendingCommand)).toBe(0);
  expect(ingress).toEqual(routed.acknowledgements);
  expect(pendingCommand.hostEffects).toEqual(routed.hostEffects);
  expect(pendingCommand.commit).toBeNull();
});

test("the signed Store dispatcher binds the issued loan, stages the exact page and releases the delayed commit", async () => {
  const { owner } = fixture;
  const issued: SignedOriginalMediaLoan = {
    kind: 240,
    maximumFileBytes: 8192,
    loan: { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0, documentId: owner.scope.documentId, baseRevision: "00".repeat(32) },
    source: { kind: "text-draft", publicationRevision: "0", destinationDigest: "ab".repeat(32) },
  };
  const hostEffect = encodeBrowserActorHostEffectV1({ tag: "request-file-open", val: { req: 1n, params: {
    accept: "application/json", importAction: "semio:original-text-draft", multiple: false,
    args: { tag: "some", val: encodePackValue({ originalMedia: issued }) },
  } } });
  const expectedCommit = { operation: "8", revision: "9" };
  const ingress = (ack: unknown = null) => ({ kind: 0, originalMediaAck: ack });
  const acknowledged = (phase: string, result: string, pageIndex: number | null = null) => ingress({
    loan: issued.loan, kind: issued.kind, phase, result, pageIndex, owner: 0n, seq: 1n, extent: 3,
  });
  const staged: Array<{ cursor: Record<string, unknown>; bytes: Uint8Array }> = [];
  let pagePending = false;
  let commandPending = false;
  let commandIssued = false;
  const custodyPhases: string[] = [];
  let completionPending = false;
  let guestCommitted = false;
  let completionTurns = 0;
  const nativeCommit = { operation: 8n, revision: 9n };
  let completionOffers = 0;
  let retirement = 0;
  const docAbort = new AbortController();
  const child = {
    async invoke(path: string[], args: unknown[]) {
      if (path[1] === "stageCommandPage") {
        if (!commandIssued) { commandIssued = true; commandPending = true; return undefined; }
        staged.push({ cursor: args[0] as Record<string, unknown>, bytes: args[1] as Uint8Array });
        pagePending = true;
        return undefined;
      }
      expect(path).toEqual(["reactor", "poll"]);
      const [event] = args[0] as Array<{ tag: string; val: { control: { tag: string }; seq: bigint; owner: bigint; extent: number } }>;
      if (commandPending) { commandPending = false; return { status: { tag: "idle" }, commandIngress: { kind: 4 } }; }
      if (event?.tag === "original-media-control") {
        if (event.val.control.tag === "custody-page" || event.val.control.tag === "custody-ack") {
          const phase = event.val.control.tag; custodyPhases.push(phase);
          return ingress({ loan: issued.loan, kind: issued.kind, phase, result: "accepted", pageIndex: null, owner: 0n, seq: 1n, extent: 0, commit: null, ...(phase === "custody-page" ? { custody: { activationGeneration: BigInt(owner.activationGeneration), actionSequence: 1n } } : {}) });
        }
        expect([event.val.owner, event.val.seq, event.val.extent]).toEqual([0n, 1n, 3]);
        if (event.val.control.tag === "begin") return acknowledged("begin", "accepted");
        expect(event.val.control.tag).toBe("complete");
        ++completionOffers;
        if (guestCommitted) {
          const { originalMediaAck } = acknowledged("complete", "accepted");
          return ingress({ ...originalMediaAck!, commit: { tag: "some", val: nativeCommit } });
        }
        if (completionPending) return acknowledged("complete", "pending");
        completionPending = true;
        return acknowledged("complete", "pending");
      }
      if (pagePending) {
        pagePending = false;
        return acknowledged("page", "accepted", 0);
      }
      if (completionPending && ++completionTurns === 18) guestCommitted = true;
      return ingress();
    },
  };
  const session = {
    scope: owner.scope, pendingUiPatch: null, viewRefresh: null, child, closed: false,
    pollTail: Promise.resolve(), turnTail: Promise.resolve(), documentBinding: {}, documentBindingGeneration: 1n,
    documentBackboneReady: true, coldApplied: {}, coldTransfer: null,
    artifact: { docAbort, artifactBootstrap: null, artifactRebootstrapRequired: null, requiredTailFrontier: null, actorRecovery: DOCUMENT_ACTOR_RECOVERY_FRESH_V1 },
    lease: { fields: () => ({ scope: owner.scope, surface: { surfaceId: owner.verifiedSurfaceId, windowKindId: "terrain", appId: "terrain-app" }, package: { pluginId: "terrain-plugin" } }), browserActorPickerCustodyNegotiated: (candidate: object, app: string, window: string, action: string) => candidate === child && app === "terrain-app" && window === "terrain" && action === "issueHourlySource" },
    windowKeys: new Set(["terrain"]),
    renderedSurfaceRevisions: new Map([["terrain", owner.surfaceRevision]]), generation: BigInt(owner.activationGeneration), lastActionSequence: 0,
  };
  const pickerActions = new PickerActionRegistry(() => ({ child: session.child, activationGeneration: session.generation, closed: session.closed }), (candidate, action) => session.lease.browserActorPickerCustodyNegotiated(candidate, action.appId, action.windowKindId, action.actionId));
  const originalMedia = new SignedOriginalMediaOwner(owner.scope.documentId, () => ({ child: session.child, bindingGeneration: session.documentBindingGeneration, closed: session.closed }));
  Object.assign(session, { pickerActions, originalMedia, originalMediaTransfer: new SignedOriginalMediaTransfer(originalMedia) });
  const hub = {
    session, backbone: { assertDocumentOwnerCurrent() {} }, retirement: { close() { ++retirement; docAbort.abort(); } },
    surfaces: { async refreshDocumentSurfaces() {} },
    patches: {
      async driveTurnResult(value: unknown, __: unknown, ___: unknown, publication: { frames: number; hostEffects: Array<readonly number[]> }, _reply?: unknown, observe?: (value: unknown) => void) {
        if (observe) { observe(value); return 0; }
        publication.frames = 1;
        publication.hostEffects.push(hostEffect);
        return 0;
      },
      async reconcileUiPatches(output: unknown, _: unknown, __: unknown,
        _publication: unknown, ___: unknown, observe: (value: unknown) => void) {
        observe(output);
        return { moreWork: false, mutations: 0 };
      },
    },
  } as unknown as ConstructorParameters<typeof ReservationActionDispatch>[0];
  Object.assign(hub, { lanes: new ReservationPollLanes(hub) });
  const dispatcher = new ReservationActionDispatch(hub);
  const validator = new Ajv({ strict: true });
  validator.addSchema(schema);
  const requestValidator = validator.getSchema(schema.$id + "#/definitions/request")!;
  const resultValidator = validator.getSchema(schema.$id + "#/definitions/result")!;
  const failures: Error[] = [];
  const mailbox: BrowserActorActionMailboxV1 = new BrowserActorActionMailboxV1(request => {
    void (async () => {
      expect(requestValidator(request)).toBe(true);
      const result = await dispatcher.dispatchAction(request);
      expect(resultValidator(result)).toBe(true);
      expect(mailbox.settle(result)).toBe(true);
    })().catch(error => {
      failures.push(error);
      mailbox.close(error.message);
    });
  });
  let sequence = 1;
  const media = async (frame: SignedOriginalMediaInput["frame"], loan = issued) => {
    const request = { ...owner, kind: "browser-actor-action" as const, actionSequence: ++sequence, payload: { kind: "original-media" as const, issued: loan, frame } };
    expect(requestValidator(request)).toBe(true);
    const result = await dispatcher.dispatchAction(request);
    expect(resultValidator(result)).toBe(true);
    if (result.reason) throw new Error(result.reason);
    return result;
  };
  const begin = { phase: "begin", extent: 3, name: "hourly.json", mediaType: "application/json" } as const;

  const start = await mailbox.dispatchCommand(owner, { address: { pluginId: "terrain-plugin", appId: "terrain-app", modeId: "edit", windowKindId: "terrain", windowInstanceId: "terrain", actionId: "issueHourlySource" }, arguments: {} } as never, { activeModeId: "edit", activeWindowKindId: "terrain", windowId: "terrain" } as never);
  expect(start).toMatchObject({ outcome: "guest-applied" });
  expect(custodyPhases).toEqual(["custody-page", "custody-ack"]);
  expect(start.hostEffects).toEqual([hostEffect]);
  expect(start.commit).toBeNull();

  const wrong = { ...issued, source: { ...issued.source!, destinationDigest: "ef".repeat(32) } };
  await expect(media(begin, wrong)).rejects.toThrow("signed-original-media.stale-owner");
  expect(staged).toHaveLength(0);
  expect((await media(begin)).originalMediaReceipt?.result).toBe("accepted");
  await expect(media({ phase: "complete" })).rejects.toThrow("signed-original-media.incomplete");
  expect((await media({ phase: "page", index: 0, bytes: [65, 66, 67] })).originalMediaReceipt?.result).toBe("accepted");
  const pending = await media({ phase: "complete" });
  expect(pending.originalMediaReceipt?.result).toBe("pending");
  expect(pending.commit).toBeNull();
  const unobserved = await media({ phase: "complete" });
  expect(unobserved.originalMediaReceipt?.result).toBe("pending");
  expect(unobserved.commit).toBeNull();
  const complete = await media({ phase: "complete" });
  expect(complete.originalMediaReceipt?.result).toBe("accepted");
  expect(complete.commit).toEqual(expectedCommit);
  expect(completionOffers).toBe(3);
  expect(staged).toHaveLength(1);
  expect(staged[0]!.cursor).toMatchObject({ instance: 0, owner: 0n, seq: 1n, generation: 2n, pageIndex: 0, pageCount: 1, metadata: 3 });
  expect([...staged[0]!.bytes]).toEqual([65, 66, 67]);
  await expect(media({ phase: "cancel" })).rejects.toThrow("signed-original-media.stale-owner");
  expect(failures).toEqual([]);
  expect(retirement).toBe(0);
});
