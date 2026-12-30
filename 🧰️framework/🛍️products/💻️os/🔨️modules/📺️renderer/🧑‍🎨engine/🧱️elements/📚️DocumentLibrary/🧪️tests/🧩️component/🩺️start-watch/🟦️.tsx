import { DatabaseSync } from "node:sqlite";
import { describe, expect, it } from "vitest";
import { createOpeningSignalsV1, openingAfterStallV1, openingOverV1, followNewerV1, visibleWaitV1, START_WATCH_V1, takeOpeningFaultV1, watchStartV1 } from "../../../🧭️session/🟦️.ts";
import { announcePluginUiRefusedV1, pluginUiRefusedV1 } from "../../../../🔌️PluginRuntime/🧺️handle-ui-intake/rejection.ts";
import storedLookupCases from "./stored-lookup.json" with { type: "json" };

const { currentSignsV1, onCameraAskedV1, askCameraV1, cameraThereV1, renewSignsV1 } = createOpeningSignalsV1();

/** ⏱️ A clock that only moves when the law moves it. */
function clock() {
  let at = 0;
  const waiting: { due: number; wake: () => void }[] = [];
  const turn = async () => { for (let i = 0; i < 20; i++) await Promise.resolve(); };
  return {
    now: () => at,
    wait: (milliseconds: number) => new Promise<void>((wake) => { waiting.push({ due: at + milliseconds, wake }); }),
    pass: async (milliseconds: number) => { await turn(); at += milliseconds; for (const row of waiting.filter((row) => row.due <= at)) row.wake(); await turn(); },
  };
}

function start(options: { changed?: boolean; reloadedAt?: number | null; camera?: boolean; stored?: boolean | (() => Promise<boolean>); superseded?: boolean; confirmed?: () => Promise<boolean> } = {}) {
  const time = clock(), done: string[] = [];
  const sign = () => { let give!: () => void; const seen = new Promise<void>((resolve) => { give = resolve; }); return { seen, give }; };
  const bound = sign(), delivered = sign(), answered = sign(), shown = sign(), refused = sign();
  const outcome = watchStartV1({
    bound: bound.seen, delivered: delivered.seen, answered: answered.seen, shown: shown.seen, refused: refused.seen, wait: time.wait, now: time.now,
    changed: () => options.changed ?? false,
    camera: () => options.camera ?? true,
    superseded: () => options.superseded ?? false,
    confirmed: options.confirmed ?? (async () => true),
    stored: () => typeof options.stored === "function" ? options.stored() : options.stored ?? true,
    reloadedAt: () => options.reloadedAt ?? null,
    reload: () => done.push("reload"),
    stuck: () => done.push("panel"),
    log: (line) => done.push(line),
  });
  return { time, done, bound, delivered, answered, shown, refused, outcome };
}

describe("a start without a sign of life", () => {
  it("reloads a silent program once", async () => {
    const run = start();
    run.bound.give();
    run.delivered.give();
    await run.time.pass(START_WATCH_V1.picture);
    expect(await run.outcome).toBe("reloaded");
    expect(run.done).toEqual(["start.reloaded: no answer", "reload"]);
  });
  it("leaves a slow but living program alone", async () => {
    const run = start();
    await run.time.pass(START_WATCH_V1.bound - 1);
    run.bound.give();
    await run.time.pass(START_WATCH_V1.picture - 1);
    run.delivered.give();
    await run.time.pass(0);
    run.answered.give();
    run.shown.give();
    await run.time.pass(START_WATCH_V1.answer);
    expect(await run.outcome).toBe("alive");
    expect(run.done).toEqual([]);
  });
  it("is released at once by a refused window, and neither reloads nor shows the way out", async () => {
    for (const changed of [false, true]) {
      const run = start({ changed, reloadedAt: 0 });
      run.bound.give();
      run.refused.give();
      await run.time.pass(0);
      expect(await run.outcome).toBe("alive");
      expect(run.done).toEqual(["start.window-refused: the program lives, its refused window says why"]);
    }
  });
  it("remembers a window refused before the watch began, for that program only", async () => {
    announcePluginUiRefusedV1("gltf:1");
    let other = false;
    void pluginUiRefusedV1("gltf:2").then(() => { other = true; });
    await pluginUiRefusedV1("gltf:1");
    expect(other).toBe(false);
  });
  it("does not take one confirmed report for all of them", async () => {
    for (const confirmed of [async () => false, () => new Promise<boolean>(() => {})]) {
      const run = start({ confirmed });
      run.bound.give();
      run.delivered.give();
      run.answered.give();
      run.shown.give();
      await run.time.pass(START_WATCH_V1.answer);
      await run.time.pass(START_WATCH_V1.answer);
      expect(await run.outcome).toBe("reloaded");
      expect(run.done).toEqual(["start.reloaded: a report was left unconfirmed", "reload"]);
    }
  });
  it("does not end a newer opening when a previous drawing finally confirms", async () => {
    let finishConfirmation!: (confirmed: boolean) => void;
    const confirmation = new Promise<boolean>((resolve) => { finishConfirmation = resolve; });
    const options = { superseded: false, confirmed: () => confirmation };
    const run = start(options);
    run.bound.give();
    run.delivered.give();
    run.answered.give();
    run.shown.give();
    await run.time.pass(START_WATCH_V1.answer);
    options.superseded = true;
    finishConfirmation(true);
    expect(await run.outcome).toBe("superseded");
    expect(run.done).toEqual([]);
  });
  it("counts every report of an opening", async () => {
    const signs = renewSignsV1(), first = signs.report(), second = signs.report();
    first.confirm();
    await signs.answered;
    second.fail();
    expect(await signs.confirmed()).toBe(false);
    const clean = renewSignsV1();
    clean.report().confirm();
    clean.report().dismiss();
    expect(await clean.confirmed()).toBe(true);
  });
  it("shows the way out instead for a changed document, and the second time", async () => {
    for (const options of [{ changed: true }, { reloadedAt: -1 }, { stored: false }]) {
      const run = start(options);
      run.bound.give();
      run.delivered.give();
      await run.time.pass(START_WATCH_V1.picture);
      expect(await run.outcome).toBe("stuck");
      expect(run.done.at(-1)).toBe("panel");
      expect(run.done).not.toContain("reload");
    }
  });
  for (const row of storedLookupCases) {
    it(`rechecks document ownership after reading the stored drawing: ${row.name}`, async () => {
      const options = { changed: false, superseded: false, stored: () => lookup };
      let finishLookup!: (stored: boolean) => void;
      const lookup = new Promise<boolean>((resolve) => { finishLookup = resolve; });
      const run = start(options);
      run.bound.give();
      run.delivered.give();
      await run.time.pass(START_WATCH_V1.picture);
      options.changed = row.changed;
      options.superseded = row.superseded;
      finishLookup(true);
      const database = new DatabaseSync(":memory:");
      const expected = database.prepare(
        "SELECT CASE WHEN ? THEN 'superseded' WHEN ? THEN 'stuck' ELSE 'reloaded' END AS outcome",
      ).get(Number(row.superseded), Number(row.changed));
      database.close();
      expect(expected?.outcome).toBe(row.outcome);
      expect(await run.outcome).toBe(row.outcome);
      expect(run.done).toEqual(row.events);
    });
  }
  it("shows the way out when the shell never binds the started program", async () => {
    const run = start();
    await run.time.pass(START_WATCH_V1.bound);
    expect(await run.outcome).toBe("stuck");
    expect(run.done).toEqual(["start.stuck: the shell never bound the started program", "panel"]);
  });
});

describe("every opening of a document", () => {
  it("judges by the canvas or a sent report, never by what the app declares", async () => {
    const signs = renewSignsV1();
    expect(cameraThereV1(signs)).toBe(false);
    const leave = onCameraAskedV1(() => {});
    expect(cameraThereV1(signs)).toBe(true);
    leave();
    signs.report().dismiss();
    expect(cameraThereV1(signs)).toBe(true);
    const run = start({ camera: false });
    run.bound.give();
    await run.time.pass(START_WATCH_V1.delivery);
    await run.time.pass(START_WATCH_V1.picture);
    expect(await run.outcome).toBe("alive");
    expect(run.done).toEqual([]);
  });
  it("says nothing about an opening another one has replaced", async () => {
    const run = start({ superseded: true });
    run.bound.give();
    run.delivered.give();
    await run.time.pass(START_WATCH_V1.picture);
    expect(await run.outcome).toBe("superseded");
    expect(run.done).toEqual([]);
  });
  it("leaves the cover of a later opening alone when an earlier one without a camera ends its watch", async () => {
    const run = start({ camera: false, superseded: true });
    run.bound.give();
    await run.time.pass(START_WATCH_V1.delivery);
    await run.time.pass(START_WATCH_V1.picture);
    expect(await run.outcome).toBe("superseded");
  });
  it("starts its own signs, which an earlier report cannot answer", async () => {
    const earlier = currentSignsV1(), signs = renewSignsV1();
    let answered = false;
    void signs.answered.then(() => { answered = true; });
    earlier.answer();
    await Promise.resolve();
    expect(currentSignsV1()).toBe(signs);
    expect(answered).toBe(false);
    earlier.present();
    await signs.presented;
  });
  it("asks the canvases that are there for their camera", () => {
    let reports = 0;
    const leave = onCameraAskedV1(() => { reports++; });
    askCameraV1();
    leave();
    askCameraV1();
    expect(reports).toBe(1);
  });
});

describe("the forced fault of a test build", () => {
  const storage = (value: string | null) => {
    const held = new Map(value === null ? [] : [["semio-test:opening-fault", value]]);
    return { getItem: (key: string) => held.get(key) ?? null, setItem: (key: string, next: string) => void held.set(key, next) };
  };
  it("strikes the named opening once in a page session, or every one", () => {
    const session = storage(null), later = storage("busy@later");
    expect(takeOpeningFaultV1(later, session, "start")).toBe(null);
    expect(takeOpeningFaultV1(later, session, "later")?.busy).toBe(true);
    expect(takeOpeningFaultV1(later, session, "later")).toBe(null);
    const every = storage("swallow-first@every");
    for (const opening of ["start", "later"] as const) expect(takeOpeningFaultV1(every, session, opening)?.swallows(0)).toBe(true);
    expect(takeOpeningFaultV1(storage(null), storage(null), "start")).toBe(null);
  });
  it("leaves the chosen report unanswered", async () => {
    const forced = (fault: string) => takeOpeningFaultV1(storage(`${fault}@every`), storage(null), "later");
    for (const [fault, answers] of [["swallow-first", false], ["swallow-second", true]] as const) {
      const signs = renewSignsV1(forced(fault)), first = signs.report(), second = signs.report();
      let answered = false, settled = false;
      void signs.answered.then(() => { answered = true; });
      void signs.confirmed().then(() => { settled = true; });
      first.confirm();
      if (!answers) second.fail();
      else second.confirm();
      for (let i = 0; i < 10; i++) await Promise.resolve();
      expect([answered, settled]).toEqual([answers, false]);
    }
    expect(renewSignsV1(forced("busy")).busy).toBe(true);
    renewSignsV1();
  });
});

describe("a slow start", () => {
  for (const seconds of [5, 35, 120]) {
    for (const changed of [false, true]) {
      it(`leaves a program that answers after ${seconds} s alone${changed ? ", the person having edited" : ""}`, async () => {
        const run = start({ changed });
        run.bound.give();
        run.delivered.give();
        await run.time.pass(seconds * 1000);
        run.answered.give();
        run.shown.give();
        await run.time.pass(START_WATCH_V1.answer);
        expect(await run.outcome).toBe("alive");
        expect(run.done).toEqual([]);
      });
    }
  }

  it("takes no input while a stalled drawing has stored nothing, and lifts the message when the answer comes", async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => { answer = resolve; });
    const done: string[] = [];
    openingAfterStallV1({ changed: false, answered, shown: Promise.resolve(), superseded: () => false, end: () => done.push("input"), clear: () => done.push("message gone") });
    for (let turn = 0; turn < 5; turn++) await Promise.resolve();
    expect(done).toEqual([]);
    answer();
    for (let turn = 0; turn < 5; turn++) await Promise.resolve();
    expect(done).toEqual(["input", "message gone"]);
  });
});

describe("any kind of window", () => {
  const answered = async (options: { camera: boolean; shown: boolean }) => {
    const run = start({ camera: options.camera });
    run.bound.give();
    run.delivered.give();
    run.answered.give();
    if (options.shown) run.shown.give();
    await run.time.pass(START_WATCH_V1.picture);
    await run.time.pass(START_WATCH_V1.answer);
    expect(await run.outcome).toBe("alive");
    expect(run.done).toEqual([]);
  };

  for (const [window, options] of [["a tree alone or no view at all", { camera: false, shown: false }], ["a board that keeps its view", { camera: false, shown: true }], ["a viewer", { camera: true, shown: true }], ["two boards, one of them keeping its view", { camera: true, shown: true }]] as const) {
    it(`${window} is not called stuck once the program has the document open`, () => answered(options));
  }

  it("counts no time while the page is in a background tab", async () => {
    let hidden = true, done = false, steps = 0;
    const listeners = new Set<() => void>();
    const waiting = visibleWaitV1(3_000, { hidden: () => hidden, subscribe: (listener) => { listeners.add(listener); return () => void listeners.delete(listener); } }, async () => { steps += 1; }).then(() => { done = true; });
    for (let turn = 0; turn < 20; turn++) await Promise.resolve();
    expect([done, steps]).toEqual([false, 0]);
    hidden = false;
    for (const listener of [...listeners]) listener();
    await waiting;
    expect([done, steps, listeners.size]).toEqual([true, 3, 0]);
  });
});

describe("a second tab that only shows the document", () => {
  const turns = async () => { for (let turn = 0; turn < 10; turn++) await Promise.resolve(); };
  const never = new Promise<void>(() => {});

  it("is open as soon as the program has the document, although no picture and no camera is ever reported", async () => {
    let ended = 0;
    openingOverV1({ answered: Promise.resolve(), shown: never, viewer: () => true, superseded: () => false, end: () => { ended += 1; } });
    await turns();
    expect(ended).toBe(1);
  });

  it("an editor waits for the picture too, and for nothing else", async () => {
    let ended = 0, draw!: () => void;
    openingOverV1({ answered: Promise.resolve(), shown: new Promise<void>((resolve) => { draw = resolve; }), viewer: () => false, superseded: () => false, end: () => { ended += 1; } });
    await turns();
    expect(ended).toBe(0);
    draw();
    await turns();
    expect(ended).toBe(1);
  });
});

describe("a tab that only shows the document, while the other one edits", () => {
  it("shows the stored drawing anew once it stops changing, and nothing after it stopped following", () => {
    let listener!: (change: Readonly<{ id: string; revision: number | null }>) => void, pending: (() => void) | null = null, shown = 0;
    const stop = followNewerV1({ id: "a", subscribe: (heard) => { listener = heard; return () => {}; }, show: () => { shown += 1; }, quiet: 1_500, delay: (run) => { pending = run; return () => { pending = null; }; } });
    listener({ id: "b", revision: 2 });
    listener({ id: "a", revision: null });
    expect(pending).toBeNull();
    listener({ id: "a", revision: 2 });
    listener({ id: "a", revision: 3 });
    (pending as unknown as () => void)();
    expect(shown).toBe(1);
    listener({ id: "a", revision: 4 });
    stop();
    expect(pending).toBeNull();
  });
});
