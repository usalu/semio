import { expect, test } from "bun:test";
import { encodeAppFrame, encodePackValue } from "../../../../../../🟦️";
import type { BrowserActorActionPublication } from "../../../🧩️actor-wire-helpers/🟦️.ts";
import { ReservationTurnEffects } from "../🟦️.ts";

const started = { operationId: "18446744073709551615", generation: "2" };
const bytes = new Uint8Array();
const frame = (sequence: number, output: typeof started | null, invocationId: string) => encodeAppFrame({ Invocation: {
  in_reply_to: sequence, output: encodePackValue(output), diagnostics: bytes, ui_scope: bytes, history_patch: bytes, messages: bytes,
  mutations: encodePackValue([]), inverse_group: encodePackValue({ invocationId, mutations: [], inverseMutations: [] }),
} });
const turn = (...frames: Uint8Array[]) => ({ status: { tag: "idle" }, effects: frames.map(payload => ({ tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload } })) });
const publication = (): BrowserActorActionPublication => ({ kind: "app-command", sequence: 7, frames: 0, commit: null, refusals: [], hostEffects: [], historyPatches: [] });

test("the verified child owns exactly one operation start for the addressed command", async () => {
  const child = {}, session = { child, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const scope = { child: child as never, assertCurrent: () => {} }, mode = publication();
  const receipt = frame(7, started, `operation:${started.operationId}:${started.generation}`);
  const result = await effects.routeTurnEffects(turn(receipt), mode, undefined, scope);
  expect(result.publications).toBe(1);
  expect(mode.started).toEqual(started);
  await expect(effects.routeTurnEffects(turn(receipt), mode, undefined, scope)).rejects.toThrow("action-publication-mismatch");
  await expect(effects.routeTurnEffects(turn(receipt, receipt), publication(), undefined, scope)).rejects.toThrow("action-publication-mismatch");
  await expect(effects.routeTurnEffects(turn(receipt), publication(), undefined, { ...scope, child: {} as never })).rejects.toThrow("action-owner-mismatch");
  await expect(effects.routeTurnEffects(turn(receipt), { ...publication(), sequence: 8 }, undefined, scope)).rejects.toThrow("foreign frame");
  const ordinary = publication();
  await effects.routeTurnEffects(turn(frame(7, started, "ordinary:0")), ordinary, undefined, scope);
  expect(ordinary.started).toBeUndefined();
  const intent: BrowserActorActionPublication = { ...publication(), kind: "ui-intent" };
  expect((await effects.routeTurnEffects(turn(receipt), intent, undefined, scope)).publications).toBe(1);
  expect(intent.started).toEqual(started);
});
