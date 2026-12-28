import { expect, test } from "bun:test";
import { TurnScheduler } from "../../../../../../../../../🔨️modules/🎭️actor/🧵️turn-scheduler/🟦️.ts";
import { drainPollLaneV1 } from "../🟦️.ts";
import stallPolicy from "../../../../../../🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json" with { type: "json" };
import { COMMAND_STALL_CONTRACT_V1, commandNoProgressMessageV1, createNoProgressWatchV1, commandStallBandTextV1, commandStalledMessageV1, commandStalledTextV1, createCommandStallWatchV1, isCommandStalledFaultV1 } from "../🟦️.ts";

const clock = () => {
  const timers: Array<() => void> = [];
  return { timers, now: () => 0, setTimer: (run: () => void) => { timers.push(run); return timers.length - 1; }, clearTimer: () => undefined };
};

test("a waiting job step is served within one poll of each stream that only waits for it", async () => {
  const macro = () => new Promise<void>((resolve) => { const channel = new MessageChannel(); channel.port1.onmessage = () => { channel.port1.close(); resolve(); }; channel.port2.postMessage(0); });
  const scheduler = new TurnScheduler({ mailboxCapacity: 64, budgetFor: () => undefined, runTurn: async (_actor: string, payload: { run: () => Promise<void> }) => payload.run() });
  const turn = (lane: "UserVisible" | "Background", work: () => void) => new Promise<void>((resolve) => scheduler.enqueue("actor", { lane, payload: { run: async () => { await macro(); work(); resolve(); } } }));
  let polls = 0, admittedAfter = -1;
  const stream = async () => {
    let previous: { moreWork: boolean; carried: boolean } | undefined;
    while (admittedAfter < 0 && polls < 40) { await turn(drainPollLaneV1(previous), () => { polls += 1; }); previous = { moreWork: true, carried: false }; await macro(); }
  };
  const streams = [stream(), stream()];
  await macro();
  const before = polls;
  await turn("Background", () => { admittedAfter = polls - before; });
  await Promise.all(streams);
  expect(admittedAfter).toBeGreaterThanOrEqual(0);
  expect(admittedAfter).toBeLessThanOrEqual(3);
  expect([drainPollLaneV1(undefined), drainPollLaneV1({ moreWork: true, carried: true }), drainPollLaneV1({ moreWork: false, carried: false })]).toEqual(["UserVisible", "UserVisible", "UserVisible"]);
});

test("a held lane names the operation and the stage the turn is waiting in", async () => {
  const fake = clock();
  const watch = createCommandStallWatchV1(fake, 5000);
  const warnings: string[] = [];
  const info = console.info;
  console.info = (message: string) => { warnings.push(message); };
  let stage = "queued";
  let release: () => void = () => undefined;
  const held = watch.watch({ actorId: "stdio-pdf#2", programId: "stdio-pdf", commandId: null, operation: "media-in", stage: () => stage }, () => new Promise<void>((resolve) => { release = resolve; }));
  stage = "continuation 3/64 (guest status more-work, ingress backpressure, 0 acknowledgements pending)";
  fake.timers[0]!();
  console.info = info;
  expect(warnings).toHaveLength(1);
  expect(warnings[0]).toContain("held stdio-pdf#2's lane for 5000 ms");
  expect(warnings[0]).toContain("operation: media-in");
  expect(warnings[0]).toContain("stage: continuation 3/64");
  expect(warnings[0]).toContain("slow operation");
  expect(watch.stalls()).toHaveLength(1);
  expect(commandStallBandTextV1("Raster", "Load", 5, "en-US")).toContain("5 s");
  expect(commandStallBandTextV1("Raster", "Load", 5, "en-US")).not.toContain("has not answered");
  expect(commandStallBandTextV1("Raster", "Load", 5, "de-DE")).not.toContain("antwortet seit");
  release();
  await held;
});

test("a declared command is named by its own id and an unreported stage says so", async () => {
  const fake = clock();
  const watch = createCommandStallWatchV1(fake, 5000);
  const warnings: string[] = [];
  const info = console.info;
  console.info = (message: string) => { warnings.push(message); };
  let release: () => void = () => undefined;
  const held = watch.watch({ actorId: "a#1", programId: "p", commandId: "insert-text" }, () => new Promise<void>((resolve) => { release = resolve; }));
  fake.timers[0]!();
  console.info = info;
  expect(warnings[0]).toContain("operation: insert-text, stage: unreported");
  release();
  await held;
});

test("the stalled-command fault is named and reads in both languages", () => {
  const message = commandStalledMessageV1("stdio-pdf", "media-in");
  expect(isCommandStalledFaultV1(message)).toBe(true);
  expect(message).toContain("plugin.command-stalled");
  expect(commandStalledTextV1("stdio-pdf", "media-in", "en-US")).toContain("made no progress");
  expect(commandStalledTextV1("stdio-pdf", "media-in", "de-DE")).toContain("keinen Fortschritt");
  expect(isCommandStalledFaultV1("plugin.command-page-invalid")).toBe(false);
});

test("the slow status stays cancellable without treating the first warning as a fault", async () => {
  const fake = clock(), watch = createCommandStallWatchV1(fake, 5000);
  const info = console.info;
  console.info = () => undefined;
  try {
    const outcome = watch.watch({ actorId: "raster#1", programId: "raster", commandId: null, operation: "LoadDocumentArchive" }, () => new Promise<void>(() => {})).then(() => "ran", (error: Error) => error.message);
    fake.timers[0]!();
    expect(watch.stalls()).toHaveLength(1);
    expect(watch.cancel(watch.stalls()[0]!.id)).toBe(true);
    expect(await outcome).toContain("plugin.command-cancelled");
    expect(watch.stalls()).toHaveLength(0);
  } finally { console.info = info; }
});

test("no turn holds its lane for ever: a chrome note, a standing turn and a retired document are refused", async () => {
  const fake = clock();
  const watch = createCommandStallWatchV1(fake, 5000);
  const warn = console.warn;
  console.warn = () => undefined;
  const never = () => new Promise<void>(() => undefined);
  const outcome = (held: Promise<void>) => held.then(() => "ran", (error: Error) => error.message);
  const note = outcome(watch.watch({ actorId: "a#1", programId: "p", commandId: "noteShellCommand" }, never));
  fake.timers.at(-1)!();
  expect(await note).toContain("plugin.command-cancelled");
  let done = 0;
  const moving = outcome(watch.watch({ actorId: "a#1", programId: "p", commandId: "import", progress: () => ({ phase: "work", done }) }, never));
  for (let step = 0; step < 500; step++) { done++; fake.timers.at(-1)!(); }
  expect(watch.stalls()).toHaveLength(1);
  for (let step = 0; step < 12; step++) fake.timers.at(-1)!();
  expect(await moving).toContain("plugin.command-cancelled");
  const retired = outcome(watch.watch({ actorId: "b#2", programId: "p", commandId: "export" }, never));
  watch.retire("b#2");
  expect(await retired).toContain("plugin.command-cancelled");
  expect(watch.stalls()).toHaveLength(0);
  console.warn = warn;
});

test("a guest that answers more work without visible progress is stopped at the bound, naming the step in both languages", () => {
  let at = 0;
  const noProgress = createNoProgressWatchV1(() => at, 1_000);
  expect([400, 900].map((now) => ((at = now), noProgress.observe(false)))).toEqual([undefined, undefined]);
  at = 950;
  expect(noProgress.observe(true)).toBeUndefined();
  at = 1_949;
  expect(noProgress.observe(false)).toBeUndefined();
  at = 1_950;
  expect(noProgress.observe(false)).toBe(1_000);
  const message = commandNoProgressMessageV1("remodel", "importFrames", "continuation 7/64", 1_000);
  expect(message).toContain("plugin.command-no-progress");
  expect(message).toContain("without any visible progress and was stopped at: continuation 7/64");
  expect(message).toContain("ohne sichtbaren Fortschritt");
});

test("a ten minute sleep between two turns is not a stall", () => {
  let at = 0;
  const noProgress = createNoProgressWatchV1(() => at);
  for (at = 1_000; at <= 60_000; at += 1_000) expect(noProgress.observe(false)).toBeUndefined();
  at += 600_000;
  expect(noProgress.observe(false)).toBeUndefined();
});

test("a guest that really hangs while the machine is awake is stopped at the bound, a sleep in between or not", () => {
  expect(COMMAND_STALL_CONTRACT_V1.noProgressCreditMs * 1_000).toBe(stallPolicy.ceilings.creditUs);
  for (const slept of [0, 600_000]) {
    let at = 0;
    let turns = 0;
    let quiet: number | undefined;
    const noProgress = createNoProgressWatchV1(() => at);
    while (quiet === undefined && turns < 1_000) {
      turns += 1;
      at += turns === 100 && slept > 0 ? slept : 1_000;
      quiet = noProgress.observe(false);
    }
    expect(quiet).toBeGreaterThanOrEqual(COMMAND_STALL_CONTRACT_V1.noProgressBoundMs);
    expect(turns).toBe(slept > 0 ? 296 : 300);
  }
});
