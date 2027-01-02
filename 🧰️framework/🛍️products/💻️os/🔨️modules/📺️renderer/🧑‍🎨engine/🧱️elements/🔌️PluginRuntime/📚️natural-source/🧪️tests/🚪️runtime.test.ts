// @vitest-environment node
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { submitPluginTurn, watchPluginTurnIngressV1 } from "../../🧵️turn-dispatch/🟦️.ts";
import { pluginRuntimeShardTestStateV1 } from "../../🛰️runtime-singletons/🟦️.ts";
import { createNaturalSourceRuntimeV1, type NaturalSourceLaneV1 } from "../🚪️runtime/🟦️.ts";
import type { NaturalSourceCrossingV1 } from "../🟦️.ts";
import abortAdmission from "./abort-admission.json" with { type: "json" };
import pagedOpenFailure from "./paged-open-failure.json" with { type: "json" };

const declaration = { formatKind: "s.stdio.ifc@4", extension: ".ifc", mediaType: "application/x-ifc", binary: true };
const control = () => ({ signal: new AbortController().signal, progress: () => {} });

/** 🎭️ A fake guest behind the runtime's ports: it accepts everything, or refuses the named phase. */
function harness(options: { readonly refuse?: "prepare" | "page"; readonly openFault?: () => Error; readonly effects?: boolean; readonly onPage?: () => void } = {}) {
  const events: { kind: string; payload: unknown }[] = [];
  const settled: number[] = [];
  let extent = 0, instanceId = 41, pages = 0;
  const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId };
  const answer = (phase: string, pageIndex?: number) => ({
    tag: "natural-source-ack",
    val: { loan, owner: BigInt(instanceId), seq: 9n, kind: 241, extent, phase, pageIndex, result: options.refuse === phase ? "refused" : "accepted" },
  });
  const lane: NaturalSourceLaneV1 = {
    seq: 9n,
    turn: async (sent, page: NaturalSourceCrossingV1["page"]) => {
      let ingress;
      if (page) {
        const last = page.cursor.pageIndex + page.following!.length;
        pages += page.following!.length + 1;
        options.onPage?.();
        ingress = answer("page", last);
      } else {
        const event = sent.at(-1)!;
        const payload = event.payload as { extent: number; control?: string };
        events.push({ kind: event.kind, payload });
        if (event.kind === "natural-source-prepare") extent = payload.extent;
        ingress = answer(event.kind === "natural-source-prepare" ? "prepare" : payload.control!);
      }
      const turn = { effects: options.effects ? [{ tag: "notify" }] : [], uiPatches: [], presence: [], nextWake: null, commandIngress: ingress };
      return { observed: [turn as never], acknowledgements: [] };
    },
    settle: async (turns) => void settled.push(turns.length),
  };
  const openInstance = vi.fn(async () => {
    if (options.openFault) throw options.openFault();
    return instanceId;
  });
  const destroyInstance = vi.fn(async () => {});
  const runtime = createNaturalSourceRuntimeV1({ openInstance, destroyInstance, holdLane: (_id, run) => run(lane), yieldTurn: async () => {}, now: () => 0 });
  return { runtime, events, settled, openInstance, destroyInstance, pages: () => pages };
}

describe("natural source open and action calls", () => {
  it.each(abortAdmission)("does not admit cancellation case $case", async (row) => {
    const controller = new AbortController();
    const reason = new DOMException("cancelled before lane admission", "AbortError");
    let created = 0, lanes = 0;
    const retired: number[] = [];
    const runtime = createNaturalSourceRuntimeV1({
      openInstance: async () => { created++; controller.abort(reason); return 41; },
      destroyInstance: async instance => { retired.push(instance); },
      holdLane: async () => { lanes++; throw new Error("cancelled transfer entered the command lane"); },
      yieldTurn: async () => {},
      now: () => 0,
    });
    const control = { signal: controller.signal, progress: () => {} }, file = new Blob(["source"]);
    if (row.mode === "action") controller.abort(reason);
    const operation = row.mode === "open" ? runtime.openNaturalSource("app", declaration, file, control) :
      runtime.sendNaturalSourceAction(41, declaration, { id: "import", args: new Uint8Array() }, file, control);
    await expect(operation).rejects.toBe(reason);
    expect({ created, lanes, retired }).toEqual({ created: row.created, lanes: row.lanes, retired: row.retired });
  });

  it("opens an instance from the file and keeps it", async () => {
    const guest = harness();
    expect(await guest.runtime.openNaturalSource("app", declaration, new Blob(["x".repeat(3 << 20)]), control())).toBe(41);
    expect(guest.openInstance).toHaveBeenCalledWith("app", declaration, 3 << 20);
    expect(guest.pages()).toBe(48);
    expect(guest.destroyInstance).not.toHaveBeenCalled();
  });

  it("answers null and closes the instance when prepare is refused", async () => {
    const guest = harness({ refuse: "prepare" });
    expect(await guest.runtime.openNaturalSource("app", declaration, new Blob(["x"]), control())).toBeNull();
    expect(guest.destroyInstance).toHaveBeenCalledWith(41);
  });

  it.each(pagedOpenFailure)("preserves $case without retiring an uncreated instance", async (row) => {
    const controller = new AbortController();
    const guestError = new Error("guest transport closed during open");
    const cancellation = new Error("user cancelled the file open");
    const openFault = () => {
      if (row.cancelAtOpen) controller.abort(cancellation);
      return guestError;
    };
    const guest = harness({ openFault });
    await expect(guest.runtime.openNaturalSource("app", declaration, new Blob(["x"]), {
      signal: controller.signal, progress: () => {},
    })).rejects.toBe(row.reported === "cancelled" ? cancellation : guestError);
    expect(guest.destroyInstance.mock.calls.flat()).toEqual(row.retired);
  });

  it("closes the instance and throws when a page is refused", async () => {
    const guest = harness({ refuse: "page" });
    await expect(guest.runtime.openNaturalSource("app", declaration, new Blob(["x"]), control())).rejects.toMatchObject({ reason: "refused" });
    expect(guest.destroyInstance).toHaveBeenCalledWith(41);
    expect(guest.events.at(-1)).toMatchObject({ kind: "natural-source-control", payload: { control: "cancel" } });
  });

  it("closes the instance on cancel", async () => {
    const abort = new AbortController();
    const guest = harness({ onPage: () => abort.abort() });
    await expect(guest.runtime.openNaturalSource("app", declaration, new Blob(["x".repeat(3 << 20)]), { signal: abort.signal, progress: () => {} })).rejects.toMatchObject({ name: "AbortError" });
    expect(guest.pages()).toBe(16);
    expect(guest.destroyInstance).toHaveBeenCalledWith(41);
  });

  it("sends an action's file to the live instance with the action on prepare, and keeps it", async () => {
    const guest = harness({ effects: true });
    const action = { id: "importDrawing", args: new Uint8Array([1]) };
    await guest.runtime.sendNaturalSourceAction(41, declaration, action, new Blob(["x".repeat(40 << 20)]), control());
    expect(guest.events[0]).toMatchObject({ kind: "natural-source-prepare", payload: { instanceId: 41, action } });
    expect(guest.settled.length).toBeGreaterThan(1);
    expect(guest.settled.reduce((sum, count) => sum + count, 0)).toBe(40 + guest.events.length);
    expect(guest.openInstance).not.toHaveBeenCalled();
    expect(guest.destroyInstance).not.toHaveBeenCalled();
  });
});

/** 🎟️ The guest gives a receipt once, to whichever turn of the instance polls first; these turns run through the real turn scheduler. */
const INSTANCE = 41;
type Ack = Readonly<Record<string, unknown>>;
type Event = Readonly<{ kind: string; payload: unknown }>;

/** 🎭️ Guests behind the shard client: a completion or cancellation answers `pending` and hands its receipt to the next poll of the actor, whoever sends it. */
function onceOnlyGuests() {
  const owed = new Map<string, Ack[]>();
  const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: INSTANCE };
  let extent = 0;
  const ack = (phase: string, result: string, pageIndex?: number, notice?: Uint8Array): Ack => ({ loan, owner: BigInt(INSTANCE), seq: 9n, kind: 241, extent, phase, pageIndex, result, notice });
  return {
    turn: async (actorId: string, events: readonly Event[], _budget: unknown, page?: { cursor: { pageIndex: number }; following?: readonly unknown[] }) => {
      let answer: Ack | undefined;
      const event = events[0];
      if (page) answer = ack("page", "accepted", page.cursor.pageIndex + (page.following?.length ?? 0));
      else if (!event || event.kind === "wake") answer = owed.get(actorId)?.shift();
      else if (event.kind === "natural-source-prepare") {
        extent = (event.payload as { extent: number }).extent;
        answer = ack("prepare", "accepted");
      } else if (event.kind === "natural-source-control") {
        const phase = (event.payload as { control: string }).control;
        if (phase === "begin") answer = ack(phase, "accepted");
        else {
          owed.set(actorId, [ack(phase, "accepted", undefined, phase === "complete" ? new Uint8Array([7]) : undefined)]);
          answer = ack(phase, "pending");
        }
      }
      return { uiPatches: [], effects: [], nextWake: null, commandIngress: answer && { tag: "natural-source-ack", val: answer } };
    },
    owes: (actorId: string) => owed.get(actorId)?.length ?? 0,
  };
}

const state = pluginRuntimeShardTestStateV1();
const before = state.sharedShardClient;
const shard = onceOnlyGuests();
beforeAll(() => { state.sharedShardClient = shard as never; });
afterAll(() => { state.sharedShardClient = before; });

let actors = 0;
function transfer(between: (run: { actorId: string; polls: () => number; abort: () => void; close: () => void }) => Promise<void>) {
  const actorId = `natural-source-receipts-${++actors}`;
  const abort = new AbortController();
  const notices: Uint8Array[] = [];
  let polls = 0, clock = 0, closed = false, completing = false;
  const lane: NaturalSourceLaneV1 = {
    seq: 9n,
    watch: (observe) => watchPluginTurnIngressV1(actorId, observe),
    turn: async (events, page) => {
      if (closed) throw new Error("actor-activation.retired");
      if (events[0]?.kind === "wake") polls += 1;
      if ((events[0]?.payload as { control?: string } | null)?.control === "complete") completing = true;
      return { observed: [await submitPluginTurn(actorId, events, "UserVisible", undefined, page)], acknowledgements: [] };
    },
    settle: async () => {},
  };
  const runtime = createNaturalSourceRuntimeV1({
    openInstance: async () => INSTANCE,
    destroyInstance: async () => {},
    holdLane: (_id, run) => run(lane),
    yieldTurn: async () => {
      if (completing) await between({ actorId, polls: () => polls, abort: () => abort.abort(), close: () => { closed = true; } });
    },
    now: () => (clock += 1_000),
  });
  const done = runtime.sendNaturalSourceAction(INSTANCE, declaration, { id: "import", args: new Uint8Array() }, new Blob(["x".repeat(3 << 16)]), {
    signal: abort.signal,
    progress: () => {},
    notice: (packed) => notices.push(packed),
  });
  return { done, notices, polls: () => polls };
}

const redraw = (actorId: string) => submitPluginTurn(actorId, [], "Background");

describe("natural source receipts taken by another turn of the instance", () => {
  it("completes from the receipt a redraw took, without another poll", async () => {
    let redrawn = false;
    const run = transfer(async ({ actorId }) => {
      if (redrawn) return;
      redrawn = true;
      await redraw(actorId);
      expect(shard.owes(actorId)).toBe(0);
    });
    await run.done;
    expect(run.notices).toEqual([new Uint8Array([7])]);
    expect(run.polls()).toBe(0);
  });

  it("keeps the receipt through redraws of the instance and of another document", async () => {
    let turns = 0;
    const run = transfer(async ({ actorId }) => {
      if (turns++ > 0) return;
      await redraw("natural-source-other-document");
      await redraw(actorId);
      await redraw(actorId);
      await redraw("natural-source-other-document");
    });
    await run.done;
    expect(run.notices).toHaveLength(1);
  });

  it("reports the file as taken when the user cancels after its receipt went elsewhere", async () => {
    let turns = 0;
    const run = transfer(async ({ actorId, abort }) => {
      if (turns++ > 0) return;
      await redraw(actorId);
      abort();
    });
    await run.done;
    expect(run.notices).toHaveLength(1);
  });

  it("ends a cancellation at once when a redraw takes the cancel receipt", async () => {
    let turns = 0;
    const run = transfer(async ({ actorId, abort }) => {
      turns += 1;
      if (turns === 1) abort();
      else if (turns === 2) await redraw(actorId);
    });
    await expect(run.done).rejects.toMatchObject({ name: "AbortError" });
    expect(run.polls()).toBe(0);
  });

  it("completes from the kept receipt after the document is closed", async () => {
    const run = transfer(async ({ actorId, close }) => {
      await redraw(actorId);
      close();
    });
    await run.done;
    expect(run.notices).toHaveLength(1);
  });
});

