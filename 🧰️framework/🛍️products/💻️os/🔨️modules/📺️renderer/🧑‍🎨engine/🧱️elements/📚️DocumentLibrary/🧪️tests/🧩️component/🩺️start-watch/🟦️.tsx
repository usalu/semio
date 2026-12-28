import { describe, expect, it } from "vitest";
import { createOpeningSignalsV1, START_WATCH_V1, takeOpeningFaultV1, watchStartV1 } from "../../../🧭️session/🟦️.ts";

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

function start(options: { changed?: boolean; reloadedAt?: number | null; camera?: boolean; stored?: boolean; superseded?: boolean; confirmed?: () => Promise<boolean> } = {}) {
  const time = clock(), done: string[] = [];
  const sign = () => { let give!: () => void; const seen = new Promise<void>((resolve) => { give = resolve; }); return { seen, give }; };
  const bound = sign(), delivered = sign(), answered = sign(), shown = sign();
  const outcome = watchStartV1({
    bound: bound.seen, delivered: delivered.seen, answered: answered.seen, shown: shown.seen, wait: time.wait, now: time.now,
    changed: () => options.changed ?? false,
    camera: () => options.camera ?? true,
    superseded: () => options.superseded ?? false,
    confirmed: options.confirmed ?? (async () => true),
    stored: () => options.stored ?? true,
    reloadedAt: () => options.reloadedAt ?? null,
    reload: () => done.push("reload"),
    stuck: () => done.push("panel"),
    log: (line) => done.push(line),
  });
  return { time, done, bound, delivered, answered, shown, outcome };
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
