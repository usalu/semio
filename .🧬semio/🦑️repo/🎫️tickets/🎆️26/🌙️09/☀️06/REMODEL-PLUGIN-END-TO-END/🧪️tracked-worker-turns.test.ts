import { expect, test } from "bun:test";
import { trackLegacySendV1, transferTrackedLegacySendsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📬️tracked-legacy-send/🟦️.ts";
import { createTrackedFolderRevalidatorV1, transferTrackedFolderRevalidationsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🧭️tracked-revalidation/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";

const deferred = () => { let resolve!: () => void; const promise = new Promise<void>(done => { resolve = done; }); return { promise, resolve }; };
const owner = () => {
  const turns: Promise<void>[] = [];
  const checks: (() => boolean)[] = [];
  return { turns, checks, trackLegacySend(work: () => Promise<void>, current: () => boolean) { checks.push(current); const turn = work(); turns.push(turn); return turn; } };
};
test("pre-reservation sends transfer their exact pending work and invalidate on owner replacement", async () => {
  const state = { closed: false, openClientInstanceId: "client", browserActorReservation: null } as any;
  const pending = deferred(), reservation = owner();
  const send = trackLegacySendV1(state, "client", () => pending.promise);
  state.browserActorReservation = reservation;
  transferTrackedLegacySendsV1(state, reservation as any);
  expect(reservation.turns).toHaveLength(1);
  expect(reservation.checks[0]!()).toBe(true);
  state.openClientInstanceId = "other";
  expect(reservation.checks[0]!()).toBe(false);
  pending.resolve(); await send; await reservation.turns[0];
});
test("folder wakes coalesce while every pending revalidation is transferred", async () => {
  const state = { closed: false, openClientInstanceId: "client", browserActorReservation: null } as any;
  const first = deferred(), second = deferred(), reservation = owner();
  let runs = 0;
  const refresh = createTrackedFolderRevalidatorV1(state, () => (++runs === 1 ? first.promise : second.promise));
  const a = refresh(), b = refresh(), c = refresh();
  state.browserActorReservation = reservation;
  transferTrackedFolderRevalidationsV1(state, reservation as any);
  expect(reservation.turns).toHaveLength(2);
  first.resolve(); await a; await Promise.resolve();
  expect(runs).toBe(2);
  expect(reservation.turns).toHaveLength(2);
  second.resolve(); await Promise.all([b, c, ...reservation.turns]);
  expect(runs).toBe(2);
});
test("the actual mutation barrier cannot settle before transferred work or after a prior fault", async () => {
  const state = { closed: false, openClientInstanceId: "client", browserActorReservation: null } as any;
  const barrier = new ActorMutationBarrierV1(8), pending = deferred();
  const reservation = {
    invalidateMutationPreparation: () => barrier.invalidate(),
    async trackLegacySend(work: () => Promise<void>, current: () => boolean) {
      const hold = barrier.admit(); if (!hold) { barrier.invalidate(); return; }
      let ok = false; try { await work(); ok = true; } finally { hold.finish(ok && current()); }
    },
  };
  const send = trackLegacySendV1(state, "client", () => pending.promise);
  state.browserActorReservation = reservation;
  transferTrackedLegacySendsV1(state, reservation as any);
  const pause = barrier.pause()!; let settled = false;
  const ready = pause.wait(new AbortController().signal).then(value => { settled = true; return value; });
  await Promise.resolve(); expect(settled).toBe(false);
  pending.resolve(); await send; expect(await ready).toBe(true); pause.release();
  const failed = { closed: false, openClientInstanceId: "client", browserActorReservation: null } as any;
  await expect(trackLegacySendV1(failed, "client", async () => { throw new Error("fault"); })).rejects.toThrow("fault");
  const other = new ActorMutationBarrierV1(8);
  const next = { invalidateMutationPreparation: () => other.invalidate(), trackLegacySend: reservation.trackLegacySend };
  failed.browserActorReservation = next;
  transferTrackedLegacySendsV1(failed, next as any);
  expect(await other.pause()!.wait(new AbortController().signal)).toBe(false);
});
test("the barrier stays held between a folder read and its queued follow-up", async () => {
  const state = { closed: false, openClientInstanceId: "client", browserActorReservation: null } as any;
  const barrier = new ActorMutationBarrierV1(8), first = deferred(), second = deferred();
  const reservation = {
    invalidateMutationPreparation: () => barrier.invalidate(),
    async trackLegacySend(work: () => Promise<void>, current: () => boolean) {
      const hold = barrier.admit(); if (!hold) { barrier.invalidate(); return; }
      let ok = false; try { await work(); ok = true; } finally { hold.finish(ok && current()); }
    },
  };
  let runs = 0;
  const refresh = createTrackedFolderRevalidatorV1(state, () => (++runs === 1 ? first.promise : second.promise));
  const a = refresh(), b = refresh();
  state.browserActorReservation = reservation;
  transferTrackedFolderRevalidationsV1(state, reservation as any);
  const pause = barrier.pause()!; let settled = false;
  const ready = pause.wait(new AbortController().signal).then(value => { settled = true; return value; });
  first.resolve(); await a; await Promise.resolve(); await Promise.resolve();
  expect(runs).toBe(2); expect(settled).toBe(false);
  second.resolve(); await b; expect(await ready).toBe(true); pause.release();
});
test("unconfirmed or capacity-exhausted writes invalidate the next reservation", async () => {
  for (const mode of ["unconfirmed", "capacity"] as const) {
    const state = { closed: false, openClientInstanceId: "client", browserActorReservation: null } as any;
    const pending = deferred();
    const a = trackLegacySendV1(state, "client", () => pending.promise, 1, () => mode !== "unconfirmed");
    const b = mode === "capacity" ? trackLegacySendV1(state, "client", async () => {}, 1) : Promise.resolve();
    pending.resolve(); await Promise.all([a, b]);
    let invalid = 0;
    const reservation = { invalidateMutationPreparation: () => { invalid++; }, trackLegacySend: async (work: () => Promise<void>) => work() };
    state.browserActorReservation = reservation;
    transferTrackedLegacySendsV1(state, reservation as any);
    expect(invalid).toBe(1);
  }
});
