import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { collectWgpuOpeningTurns, createWgpuActorTimers, createWgpuRequestTimers, registerWgpuActorTimers, retireWgpuActorTimers, wgpuOpeningTimerQuiet } from "../🟦️.ts";
import fixture from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/⏱️timers/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };

test("routes the original turn through opening and retains its exact timer id", async () => {
  const row = fixture.cases[0]!;
  const scheduled: Array<{ run: () => void; delay: number; cancelled: boolean }> = [];
  const scheduler = { schedule: (run: () => void, delay: number) => { const task = { run, delay, cancelled: false }; scheduled.push(task); return () => { task.cancelled = true; }; } };
  const delivered: bigint[] = [];
  let live = true;
  const owner = createWgpuActorTimers(() => live, async id => { delivered.push(id); }, error => { throw error; }, scheduler);
  const turn = { effects: [{ tag: "set-timer", val: { id: BigInt(row.id), afterMs: row.afterMs, repeat: row.repeat } }, { tag: "notify", val: {} }] };
  owner.observe({ receipts: [{}], results: [turn] });
  owner.observe(turn);
  expect(scheduled).toHaveLength(1);
  expect(scheduled[0]!.delay).toBe(row.afterMs);
  scheduled[0]!.run();
  const due = await owner.opening.next();
  expect(due?.id).toBe(BigInt(row.id));
  expect(delivered).toEqual([]);
  due!.complete();
  await Promise.resolve();
  owner.opened();
  owner.observe({ effects: [{ tag: "set-timer", val: { id: 9007199254740993n, afterMs: 0, repeat: false } }] });
  scheduled[1]!.run();
  await Promise.resolve();
  expect(delivered).toEqual([9007199254740993n]);
  owner.observe({ effects: [{ tag: "set-timer", val: { id: 8n, afterMs: 1, repeat: false } }] });
  live = false;
  owner.dispose();
  expect(scheduled[2]!.cancelled).toBe(true);
  scheduled[2]!.run();
  await Promise.resolve();
  expect(delivered).toEqual([9007199254740993n]);
});


test("an idle opening admits its due timer through the lifecycle and retains both original turns", async () => {
  const row = fixture.cases[0]!;
  const tasks: Array<() => void> = [];
  const timers = createWgpuActorTimers(() => true, async () => { throw Error("live delivery during opening"); }, error => { throw error; }, { schedule: run => { tasks.push(run); return () => {}; } });
  const first = { status: "idle", effects: [{ tag: "set-timer", val: { id: BigInt(row.id), afterMs: row.afterMs, repeat: false } }] };
  const second = { status: "more-work", effects: [], receipt: "captured" };
  timers.observe(first);
  let captured = false;
  const delivered: bigint[] = [];
  const result = collectWgpuOpeningTurns(first, timers, { check() {}, captured: () => captured, more: turn => turn.status === "more-work", quiet: () => true, poll: async () => { throw Error("unexpected poll"); }, pollTimer: async id => { delivered.push(id); captured = true; return second; } });
  tasks[0]!();
  expect(await result).toEqual([first, second]);
  expect(delivered).toEqual([BigInt(row.id)]);
  expect(first.effects[0]!.tag).toBe("set-timer");
  timers.opened();
  timers.dispose();
});


test("timer fixture matches an independent SQLite timeline", async () => {
  using database = new Database(":memory:");
  for (const row of fixture.cases) {
    let now = 0;
    const tasks: Array<{ at: number; run: () => void; cancelled: boolean }> = [];
    const scheduler = { schedule: (run: () => void, delay: number) => { const task = { at: now + delay, run, cancelled: false }; tasks.push(task); return () => { task.cancelled = true; }; } };
    const actual: string[] = [];
    const owner = createWgpuActorTimers(() => true, async id => { actual.push(String(id)); }, error => { throw error; }, scheduler);
    owner.opened();
    owner.observe({ effects: [{ tag: "set-timer", val: { id: BigInt(row.id), afterMs: row.afterMs, repeat: row.repeat } }] });
    for (const delta of row.advance) {
      const target = now + delta;
      for (;;) {
        tasks.sort((a, b) => a.at - b.at);
        const task = tasks.find(candidate => !candidate.cancelled && candidate.at <= target);
        if (!task) break;
        task.cancelled = true; now = task.at; task.run();
        await Promise.resolve(); await Promise.resolve();
      }
      now = target;
      const oracle = database.query("select case when ? < ? then 0 when ? = 0 then 1 else 1 + cast((? - ?) / max(?, 1) as integer) end as n").get(now, row.afterMs, Number(row.repeat), now, row.afterMs, row.afterMs) as { n: number };
      expect(actual).toEqual(Array(oracle.n).fill(row.id));
    }
    owner.dispose();
  }
});


test("opening retains unrelated host work instead of crossing past it", async () => {
  const tasks: Array<() => void> = [];
  const owner = createWgpuActorTimers(() => true, async () => {}, () => {}, { schedule: run => { tasks.push(run); return () => {}; } });
  const first = { status: "more-work", effects: [{ tag: "notify" }] };
  let polls = 0;
  const turns = await collectWgpuOpeningTurns(first, owner, { check() {}, captured: () => false, more: () => true, quiet: turn => turn.effects.length === 0, poll: async () => { polls++; return first; }, pollTimer: async () => { polls++; return first; } });
  expect(turns).toEqual([first]);
  expect(polls).toBe(0);
  owner.dispose();
});


test("actor loss wakes opening waiters and old cleanup cannot retire a replacement", async () => {
  const tasks: Array<{ run: () => void; cancelled: boolean }> = [];
  const scheduler = { schedule: (run: () => void) => { const task = { run, cancelled: false }; tasks.push(task); return () => { task.cancelled = true; }; } };
  const old = createWgpuActorTimers(() => true, async () => {}, () => {}, scheduler);
  const cleanup = registerWgpuActorTimers("lost", old);
  old.observe({ effects: [{ tag: "set-timer", val: { id: 7n, afterMs: 100, repeat: false } }] });
  const waiting = old.opening.next();
  retireWgpuActorTimers("lost");
  expect(await waiting).toBeUndefined();
  expect(tasks[0]!.cancelled).toBe(true);
  const replacement = createWgpuActorTimers(() => true, async () => {}, () => {}, scheduler);
  const release = registerWgpuActorTimers("lost", replacement);
  cleanup();
  replacement.observe({ effects: [{ tag: "set-timer", val: { id: 8n, afterMs: 1, repeat: false } }] });
  expect(tasks[1]!.cancelled).toBe(false);
  release();
  expect(tasks[1]!.cancelled).toBe(true);
});


test("opening quietness preserves non-timer effects and unowned wakes", () => {
  const original = { uiPatches: [], effects: [], presence: [], nextWake: 4, commandIngress: { tag: "idle" }, coldPairIngress: { tag: "idle" } };
  expect(wgpuOpeningTimerQuiet({ original, effects: [{ tag: "set-timer" }] }, true)).toBe(true);
  expect(wgpuOpeningTimerQuiet({ original, effects: [{ tag: "set-timer" }, { tag: "notify" }] }, true)).toBe(false);
  expect(wgpuOpeningTimerQuiet({ original, effects: [] }, false)).toBe(false);
});


test("an idle inbound request resumes on its owned timer without releasing the actor", async () => {
  const { driveInboundRequest } = await import("../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts");
  const { serializeWgpuActorCall } = await import("../../🧵️shard-and-actor-calls/🟦️.ts");
  const tasks: Array<() => void> = [], delivered: string[] = [];
  const scheduler = { schedule: (run: () => void) => { tasks.push(run); return () => {}; } };
  const timers = createWgpuRequestTimers(() => true, work => serializeWgpuActorCall("timer-request-test", work), async () => { throw Error("timer escaped the active request"); }, error => { throw error; }, scheduler);
  const request = timers.run(ports => driveInboundRequest({ req: 1n, capability: "evaluate", payload: Uint8Array.of(11), originInstanceId: 7, ...ports, submit: async events => {
    const event = events[0]!;
    if (event.kind === "request") { timers.owner.observe({ effects: [{ tag: "set-timer", val: { id: 8n, afterMs: 1, repeat: false } }] }); return { status: "idle", effects: [] }; }
    delivered.push(event.kind);
    expect((event.payload as { id: bigint }).id).toBe(8n);
    return { status: "idle", effects: [{ tag: "respond", val: { req: 1n, outcome: { tag: "ok", val: [11] } } }] };
  } }));
  while (!tasks.length) await Promise.resolve();
  tasks[0]!();
  const result = await request;
  expect(result.status).toBe("answered");
  expect(delivered).toEqual(["timer"]);
  timers.dispose();
});


test("cancelling a waiting request leaves its due timer for the idle actor", async () => {
  const { driveInboundRequest } = await import("../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts");
  const { serializeWgpuActorCall } = await import("../../🧵️shard-and-actor-calls/🟦️.ts");
  const tasks: Array<() => void> = [], idle = Promise.withResolvers<bigint>();
  const timers = createWgpuRequestTimers(() => true, work => serializeWgpuActorCall("cancelled-timer-request", work), async id => { idle.resolve(id); }, error => { throw error; }, { schedule: run => { tasks.push(run); return () => {}; } });
  const controller = new AbortController();
  const request = timers.run(ports => driveInboundRequest({ req: 1n, capability: "evaluate", payload: Uint8Array.of(1), originInstanceId: 7, signal: controller.signal, ...ports, submit: async () => { timers.owner.observe({ effects: [{ tag: "set-timer", val: { id: 12n, afterMs: 1, repeat: false } }] }); return { status: "idle", effects: [] }; } }));
  while (!tasks.length) await Promise.resolve();
  controller.abort();
  expect((await request).status).toBe("cancelled");
  tasks[0]!();
  expect(await idle.promise).toBe(12n);
  timers.dispose();
});


test("retiring a request actor releases an inbound timer wait", async () => {
  const { driveInboundRequest } = await import("../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts");
  const tasks: Array<() => void> = [];
  const timers = createWgpuRequestTimers(() => true, async work => work(), async () => {}, () => {}, { schedule: run => { tasks.push(run); return () => {}; } });
  const request = timers.run(ports => driveInboundRequest({ req: 1n, capability: "evaluate", payload: Uint8Array.of(1), originInstanceId: 7, ...ports, submit: async () => { timers.owner.observe({ effects: [{ tag: "set-timer", val: { id: 12n, afterMs: 100, repeat: false } }] }); return { status: "idle", effects: [] }; } }));
  while (!tasks.length) await Promise.resolve();
  timers.dispose();
  expect((await request).status).toBe("unanswered");
});
