/** 🗜️ The deputy over material in pieces: with the index alone it shows the course and knows every revision but decides nothing, a body is fetched per quiz and per language and merged language by language, a cancelled fetch holds nothing, and once its bodies arrive the deputy decides exactly as one that held every quiz whole did — the learner-lifecycle sequences replayed through bodies of one language give the views of the whole documents reduced to that language.
 * @see ../🫡️deputy-decisions/🟦️.tsx — the same sequences through a deputy that holds every quiz whole
 * @see ../../🎯️targets/⚛️react/🔨️modules/🫡️deputy/🟦️.ts */
import { describe, expect, it } from "vitest";
import { courseView, decideLearner, localesHeld, emptyLearnerState, evolveLearner, learnerView, materialRevision, monolingual, runView, type Command, type Course, type LoadedQuiz, type Quiz, type RunView } from "@semio-tech/course";
import { CourseSession, Deputy, ProctorClient, REVISED, localStore, memoryStorageOrigin, wholeMaterial, type CourseMaterial, type HeldLearner } from "@semio-tech/course-react";
import { FakeProctor, MATERIAL, QUIZ, COURSE as KIT_COURSE, TIMING, sourced, startedRun } from "../🧰️learner-journey-kit/🟦️.tsx";
import vectors from "../🧫️fixtures/🧾️learner-lifecycle/🔣️.json";

const COURSE = vectors.course as unknown as Course;
const QUIZZES = vectors.quizzes as unknown as readonly Quiz[];
const LOCALES = ["en", "de"];
const LOADED: Readonly<Record<string, LoadedQuiz>> = Object.fromEntries(QUIZZES.map((quiz) => [quiz.id, { quiz, revision: (vectors.revisions as Readonly<Record<string, string>>)[quiz.id]! }]));
const SEQUENCE = (vectors.learners as unknown as readonly { id: string; learner: string; given: Parameters<typeof evolveLearner>[1][]; steps: readonly { command: Command; now: number }[] }[]).find((candidate) => candidate.id === "happy-path")!;
const signal = new AbortController().signal;

function piecewise(): { readonly material: CourseMaterial; readonly asked: { quiz: string; locales: readonly string[] }[] } {
  const whole = wholeMaterial(COURSE, QUIZZES, LOCALES);
  const asked: { quiz: string; locales: readonly string[] }[] = [];
  return { material: { ...whole, body: async (quiz, locales, aborted) => { asked.push({ quiz, locales }); aborted.throwIfAborted(); return whole.body(quiz, locales, aborted); } }, asked };
}

function heldOf(state: ReturnType<typeof emptyLearnerState>): HeldLearner {
  const view = learnerView(state, courseView(COURSE, QUIZZES));
  const runs = Object.fromEntries(state.runs.flatMap((run) => [runView(state, run.run, LOADED)].flatMap((found) => (found === undefined ? [] : [[run.run, found] as const]))));
  return { learner: state.learner, ...(state.identity === undefined ? {} : { identity: state.identity }), ...(view === undefined ? {} : { view }), runs };
}

describe("🗜️ deputy over bodies in pieces", () => {
  it("shows the course from the index alone, without a revision or a solution, and holds no body", () => {
    const { material, asked } = piecewise();
    const deputy = new Deputy(material, undefined, ["en"]);
    expect(deputy.course).toEqual(courseView(COURSE, QUIZZES));
    expect(JSON.stringify(deputy.course)).not.toContain("revision");
    expect(QUIZZES.map((quiz) => deputy.holds(quiz.id))).toEqual(QUIZZES.map(() => false));
    expect(asked).toEqual([]);
  });

  it("refuses to decide about a quiz whose body it does not hold, and decides once it does", async () => {
    const { material, asked } = piecewise();
    const deputy = new Deputy(material, undefined, ["en"]);
    const learner = "a".repeat(32);
    const registered = evolveLearner(emptyLearnerState(learner), { type: "learner-registered", learner, identity: { kind: "anonymous" }, at: 1 });
    const start: Command = { type: "start-run", id: "c".repeat(32), learner, run: "b".repeat(32), quiz: QUIZZES[0]!.id, challenge: "medium", at: 2 };
    expect(deputy.quizOf(registered, start)).toBe(QUIZZES[0]!.id);
    expect(() => deputy.decide(registered, start, 2)).toThrow(/not held/u);
    await deputy.ensure(QUIZZES[0]!.id, signal);
    await deputy.ensure(QUIZZES[0]!.id, signal);
    expect(asked).toEqual([{ quiz: QUIZZES[0]!.id, locales: ["en"] }]);
    expect(deputy.holds(QUIZZES[0]!.id)).toBe(true);
    expect(deputy.decide(registered, start, 2)).toMatchObject({ events: [{ type: "run-started", revision: materialRevision(QUIZZES[0]!) }] });
  });

  it("fetches the other language alone when the device switches to it, and merges it into the body held", async () => {
    const { material, asked } = piecewise();
    const deputy = new Deputy(material, undefined, ["en"]);
    const quiz = QUIZZES[0]!;
    await deputy.ensure(quiz.id, signal);
    deputy.speak("de");
    expect(deputy.holds(quiz.id)).toBe(false);
    await deputy.ensure(quiz.id, signal);
    expect(asked).toEqual([{ quiz: quiz.id, locales: ["en"] }, { quiz: quiz.id, locales: ["de"] }]);
    const learner = "a".repeat(32);
    const registered = evolveLearner(emptyLearnerState(learner), { type: "learner-registered", learner, identity: { kind: "anonymous" }, at: 1 });
    const started = deputy.decide(registered, { type: "start-run", id: "c".repeat(32), learner, run: "b".repeat(32), quiz: quiz.id, challenge: "medium", at: 2 }, 2);
    if ("rejection" in started) throw new Error(started.rejection);
    const after = started.events.reduce(evolveLearner, registered);
    expect(deputy.runView(after, "b".repeat(32))).toEqual(runView(after, "b".repeat(32), { [quiz.id]: { quiz, revision: materialRevision(quiz) } }));
  });

  it("holds nothing of a cancelled fetch and fetches again afterwards", async () => {
    const { material } = piecewise();
    const deputy = new Deputy(material, undefined, ["en"]);
    const cancelled = new AbortController();
    const pending = deputy.ensure(QUIZZES[0]!.id, cancelled.signal);
    cancelled.abort(new Error("left"));
    await expect(pending).rejects.toThrow("left");
    expect(deputy.holds(QUIZZES[0]!.id)).toBe(false);
    await deputy.ensure(QUIZZES[0]!.id, signal);
    expect(deputy.holds(QUIZZES[0]!.id)).toBe(true);
  });

  it("leaves a body that cannot be fetched unheld, and a quiz the material does not name alone", async () => {
    const { material } = piecewise();
    const failing = new Deputy({ ...material, body: async () => { throw new Error("offline"); } }, undefined, ["en"]);
    await expect(failing.ensure(QUIZZES[0]!.id, signal)).rejects.toThrow("offline");
    expect(failing.holds(QUIZZES[0]!.id)).toBe(false);
    const deputy = new Deputy(material, undefined, ["en"]);
    await deputy.ensure("nothing-like-it", signal);
    expect(deputy.knows("nothing-like-it")).toBe(false);
  });

  it("counts an open run of a quiz whose body has not arrived as current, and sees a revised sheet once it has", async () => {
    const { material } = piecewise();
    const deputy = new Deputy(material, undefined, ["en"]);
    const quiz = QUIZZES[0]!;
    const learner = "a".repeat(32);
    const run = "b".repeat(32);
    const registered = evolveLearner(emptyLearnerState(learner), { type: "learner-registered", learner, identity: { kind: "anonymous" }, at: 1 });
    const started = decideLearner(registered, { type: "start-run", id: "c".repeat(32), learner, run, quiz: quiz.id, challenge: "medium", at: 2 }, { now: 2, course: COURSE, quizzes: LOADED, limits: vectors.limits });
    if ("rejection" in started) throw new Error(started.rejection);
    const held = heldOf(started.events.reduce(evolveLearner, registered));
    expect(deputy.state(held).runs[0]?.revision).toBe(deputy.course.quizzes.length > 0 ? wholeMaterial(COURSE, QUIZZES).quizzes.find((entry) => entry.id === quiz.id)!.revision : "");
    await deputy.ensure(quiz.id, signal);
    expect(deputy.state(held).runs[0]?.revision).not.toBe(REVISED);
    const view = held.runs[run]!;
    const revised: RunView = { ...view, sheet: { ...view.sheet, tasks: view.sheet.tasks.slice(1) } };
    expect(deputy.state({ ...held, runs: { [run]: revised } }).runs[0]?.revision).toBe(REVISED);
  });

  it("replays the happy path through bodies of one language and gives the views of the whole documents reduced to it", async () => {
    const { material } = piecewise();
    const deputy = new Deputy(material, undefined, ["en"]);
    const reduced = <T,>(value: T): T => monolingual(value, ["en"], LOCALES);
    let exact = SEQUENCE.given.reduce(evolveLearner, emptyLearnerState(SEQUENCE.learner));
    let held = heldOf(exact);
    for (const step of SEQUENCE.steps) {
      const quiz = deputy.quizOf(deputy.state(held), step.command);
      if (quiz !== undefined) await deputy.ensure(quiz, signal);
      const expected = decideLearner(exact, step.command, { now: step.now, course: COURSE, quizzes: LOADED, limits: vectors.limits });
      const before = deputy.state(held);
      const decided = deputy.decide(before, step.command, step.now);
      expect("rejection" in decided ? decided : decided.events.map((event) => event.type), step.command.type).toEqual("rejection" in expected ? expected : expected.events.map((event) => event.type));
      if ("rejection" in expected || "rejection" in decided) continue;
      exact = expected.events.reduce(evolveLearner, exact);
      const after = decided.events.reduce(evolveLearner, before);
      const runs: Record<string, RunView> = { ...held.runs };
      for (const run of after.runs) runs[run.run] = deputy.runView(after, run.run)!;
      const view = deputy.learnerView(after);
      held = { learner: SEQUENCE.learner, ...(after.identity === undefined ? {} : { identity: after.identity }), ...(view === undefined ? {} : { view }), runs };
      expect(held).toEqual(reduced(heldOf(exact)));
    }
    expect(exact.runs.length).toBeGreaterThan(0);
    expect(deputy.languages).toEqual(["en"]);
  });
});

describe("🗜️ a session whose deputy fetches bodies as quizzes come into play", () => {
  const COURSE_QUIZ = QUIZ;

  function session(proctor: FakeProctor, bodies: CourseMaterial["body"], wanted: readonly string[] = ["en"]): { readonly session: CourseSession; readonly deputy: Deputy } {
    const whole = sourced(MATERIAL);
    const deputy = new Deputy({ ...whole, body: bodies }, undefined, wanted);
    const made = new CourseSession({ proctor: new ProctorClient(() => proctor.transport, KIT_COURSE.id), store: localStore(memoryStorageOrigin().tab(), KIT_COURSE.id), deputy, timing: TIMING });
    made.start();
    return { session: made, deputy };
  }

  it("fetches the body of the quiz a run starts on while the proctor is away, in the language shown, and plays the run on the device", async () => {
    const proctor = new FakeProctor();
    proctor.away = true;
    const asked: { quiz: string; locales: readonly string[] }[] = [];
    const { session: made } = session(proctor, async (quiz, locales, aborted) => { asked.push({ quiz, locales }); return sourced(MATERIAL).body(quiz, locales, aborted); });
    try {
      expect(asked).toEqual([]);
      const { run, tasks } = await startedRun(made);
      expect(asked).toEqual([{ quiz: COURSE_QUIZ.id, locales: ["en"] }]);
      expect(tasks.length).toBeGreaterThan(0);
      expect(localesHeld(made.getSnapshot().state.runs[run]!.sheet, ["en", "de"])).toEqual(["en"]);
    } finally {
      made.stop();
    }
  });

  it("fetches the other language of the runs it holds when the device switches to it, so the sheet of a run keeps its words", async () => {
    const proctor = new FakeProctor();
    proctor.away = true;
    const { session: made } = session(proctor, sourced(MATERIAL).body);
    try {
      const { run } = await startedRun(made);
      await made.speak("de");
      const sheet = made.getSnapshot().state.runs[run]!.sheet;
      expect(localesHeld(sheet, ["en", "de"])).toEqual(["en", "de"]);
      const english = monolingual(sheet, ["en"], ["en", "de"]);
      const rebuilt = made.getSnapshot().state.runs[run]!.sheet;
      expect(monolingual(rebuilt, ["en"], ["en", "de"])).toEqual(english);
    } finally {
      made.stop();
    }
  });

  it("fetches the body of a quiz the learner looks at, and a fetch the learner leaves is cancelled", async () => {
    const proctor = new FakeProctor();
    const aborts: boolean[] = [];
    const { session: made, deputy } = session(proctor, (quiz, locales, aborted) => new Promise((_resolve, reject) => {
      aborted.addEventListener("abort", () => { aborts.push(true); reject(aborted.reason); });
    }));
    try {
      const leaving = new AbortController();
      const preparing = made.prepare(COURSE_QUIZ.id, leaving.signal);
      leaving.abort();
      await preparing;
      expect(aborts).toEqual([true]);
      expect(deputy.holds(COURSE_QUIZ.id)).toBe(false);
    } finally {
      made.stop();
    }
  });

  it("leaves the command to the proctor when the body of its quiz cannot be fetched, and the deputy decides it once the body can", async () => {
    const proctor = new FakeProctor();
    proctor.away = true;
    let reachable = false;
    const { session: made } = session(proctor, (quiz, locales, aborted) => (reachable ? sourced(MATERIAL).body(quiz, locales, aborted) : Promise.reject(new Error("offline"))));
    try {
      expect(await made.identify({ kind: "pseudonym", handle: "Grace Hopper" }, new AbortController().signal)).toBeUndefined();
      const controller = new AbortController();
      const waiting = made.startRun(COURSE_QUIZ.id, "medium", controller.signal);
      await new Promise((resolve) => setTimeout(resolve, 50));
      expect(made.getSnapshot().state.step.screen).not.toBe("run");
      reachable = true;
      controller.abort(new Error("left"));
      await expect(waiting).rejects.toThrow("left");
      expect(await made.startRun(COURSE_QUIZ.id, "medium", new AbortController().signal)).toBeUndefined();
      expect(made.getSnapshot().state.step.screen).toBe("run");
    } finally {
      made.stop();
    }
  });
});
