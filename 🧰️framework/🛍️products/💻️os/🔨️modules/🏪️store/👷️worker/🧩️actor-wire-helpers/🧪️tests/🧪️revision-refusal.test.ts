import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createShardCommandIngressPages } from "@semio-tech/framework-actor/shard-client";
import { browserActorSettledRevisionRefusalV1 } from "../🟦️.ts";
import { encodeAppFrame, encodePackValue } from "../../../../../🟦️";
import { parseBrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { ReservationTurnEffects } from "../../🧷️actor-reservation/📤️turn-effects/🟦️.ts";
import type { BrowserActorActionPublication } from "../🟦️.ts";
import { ReservationActionDispatch } from "../../🧷️actor-reservation/🎯️action-dispatch/🟦️.ts";
import { createBrowserActorAppCommandRequestV1 } from "../../../../../../../🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts";
import { DOCUMENT_ACTOR_RECOVERY_FRESH_V1 } from "../../🚑️actor-recovery/🟦️.ts";
import fixture from "./🔣️secondary.json";

test("an exact terminal stale revision is a scoped action refusal", () => {
  const page = createShardCommandIngressPages({ owner: 0n, generation: 18n, commandIndex: 0, commandCount: 1, instance: 0, seq: 32n, command: new Uint8Array(4_097).fill(1) }).at(-1)!.cursor;
  const terminal = { ...page, pageIndex: page.pageIndex + 1 };
  const fault = new TextEncoder().encode("staging.document-revision");
  const reply = (cursor: typeof terminal, bytes = fault, kind = 5) => ({ status: { tag: "idle" }, commandIngress: { kind, cursor, fault: bytes } });
  const vectors = [reply(terminal), reply({ ...terminal, seq: 33n }), reply({ ...terminal, generation: 17n }), reply({ ...terminal, kind: 2 }), reply(page), reply(terminal, new TextEncoder().encode("staging.instance")), reply(terminal, fault, 3)];
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT ?1=5 AND ?2=?3 AND ?4=?5 AND ?6=?7 AND ?8=?9 AND ?10=?11 AS accepted");
    expect(vectors.map(row => {
      const { kind, cursor, fault: bytes } = row.commandIngress;
      const expected = oracle.get(kind, cursor.seq, page.seq, cursor.generation, page.generation, cursor.kind, page.kind, cursor.pageIndex, terminal.pageIndex, bytes, fault) as { accepted: number };
      const actual = browserActorSettledRevisionRefusalV1(row, page);
      expect(actual).toBe(Boolean(expected.accepted));
      return actual;
    })).toEqual([true, false, false, false, false, false, false]);
  } finally { db.close(); }
});

test("the mounted dispatcher applies the next action on the same actor after a revision conflict", async () => {
  const { pluginId, appId, modeId, windowKindId, actionId, ...owner } = fixture;
  const child = {};
  const artifact = { artifactBootstrap: null, artifactRebootstrapRequired: false, requiredTailFrontier: null, actorRecovery: DOCUMENT_ACTOR_RECOVERY_FRESH_V1 };
  const lease = {
    fields: () => ({ scope: owner.scope, surface: { surfaceId: owner.verifiedSurfaceId, windowKindId, appId }, package: { pluginId } }),
    browserActorPickerCustodyNegotiated: () => false,
  };
  const session = {
    generation: BigInt(owner.activationGeneration), child, lease, artifact, windowKeys: new Set([windowKindId]),
    renderedSurfaceRevisions: new Map([[windowKindId, owner.surfaceRevision]]), lastActionSequence: 0,
    pendingUiPatch: null, viewRefresh: null, documentBinding: {}, documentBackboneReady: true, coldApplied: {}, coldTransfer: null,
    pickerActions: { hasPending: () => false }, claimedDownloads: { started: () => {} }, localEffectTail: Promise.resolve(), localEffectFailure: null,
  };
  let closed = false;
  const started = { operationId: "18446744073709551615", generation: "7" };
  const blank = new Uint8Array();
  const encoded = encodeAppFrame({ Invocation: {
    in_reply_to: owner.actionSequence + 1, output: encodePackValue(started), diagnostics: blank, ui_scope: blank, history_patch: blank, messages: blank,
    mutations: encodePackValue([]), inverse_group: encodePackValue({ invocationId: `operation:${started.operationId}:${started.generation}`, mutations: [], inverseMutations: [] }),
  } });
  const hub = {
    session,
    backbone: { assertDocumentOwnerCurrent: () => expect(closed).toBe(false) },
    lanes: {
      enqueueTurn: async (run: () => unknown) => run(),
      invokeCommandPage: async (observed: object, page: { cursor: ReturnType<typeof createShardCommandIngressPages>[number]["cursor"] }) => {
        expect(observed).toBe(child);
        const first = page.cursor.seq === BigInt(owner.actionSequence);
        return {
          status: { tag: "idle" },
          commandIngress: { kind: first ? 5 : 4, cursor: { ...page.cursor, pageIndex: page.cursor.pageIndex + 1 }, fault: first ? new TextEncoder().encode("staging.document-revision") : blank },
          effects: first ? [] : [{ tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload: encoded } }],
        };
      },
    },
    patches: {
      driveTurnResult: async (turn: Parameters<ReservationTurnEffects["routeTurnEffects"]>[0], child: object, assertCurrent: () => void, publication: BrowserActorActionPublication) => {
        const routed = await new ReservationTurnEffects(hub as never).routeTurnEffects(turn, publication, undefined, { child: child as never, assertCurrent });
        publication.frames += routed.publications;
        return routed.mutations;
      },
    },
    surfaces: { refreshDocumentSurfaces: async () => {} },
    retirement: { close: () => { closed = true; } },
  };
  const dispatch = new ReservationActionDispatch(hub as never);
  const view = { locale: "en", terminology: "native", windowId: windowKindId, activeWindowKindId: windowKindId, windowInstances: [{ id: windowKindId, windowKindId }] };
  const invocation = { address: { pluginId, appId, modeId, windowKindId, windowInstanceId: windowKindId, actionId }, arguments: {}, expectedDocumentRevision: "00".repeat(32) };
  const invoke = (actionSequence: number) => dispatch.dispatchAction(createBrowserActorAppCommandRequestV1({ ...owner, actionSequence }, invocation, view as never));
  expect(await invoke(owner.actionSequence)).toMatchObject({ outcome: "rejected", reason: "action-guest-refused: staging.document-revision", mutationCount: 0 });
  expect(closed).toBe(false);
  const applied = parseBrowserActorActionResultV1(await invoke(owner.actionSequence + 1));
  expect(applied).toMatchObject({ outcome: "guest-applied", mutationCount: 0, started });
  expect(closed).toBe(false);
});
