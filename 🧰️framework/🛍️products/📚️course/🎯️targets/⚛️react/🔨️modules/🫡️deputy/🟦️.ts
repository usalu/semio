/** 🫡️ The proctor's deputy on the device: with the material a site hands in — the course and its quizzes, solutions
 * included — the quiz core's own deciders run here, so a learner registers, starts runs, submits them and earns badges
 * while the proctor cannot be reached.
 *
 * The deputy keeps nothing. The learner it decides for is derived from the views the client holds anyway (the learner
 * view and the run views, {@link Deputy.state}), a decision is the core's ({@link Deputy.decide}), and its events fold
 * back into views ({@link Deputy.learnerView}, {@link Deputy.runView}). What it decides is provisional: the command
 * still goes to the proctor, which decides it again with the same deciders and whose views replace the deputy's.
 * Where the views hold less than the proctor's stream does, the deputy decides with what there is: a run known only
 * from the learner view counts at its challenge with its score, its points and no task results, and a handle is free
 * unless the device itself holds it — the proctor settles both when it hears of them. A run's challenge and the openings
 * of its tasks come from its run view, and its held sheet must be the one the material deals at that challenge; the
 * session never has the deputy open a task of or submit a run it knows from its listing alone. An answer is never the
 * deputy's to decide — the session records it and the proctor decides it at delivery — so the count of recorded answers
 * (the proctor's cap) is rebuilt only as far as the views tell it, the answers held, and decides nothing here.
 *
 * @see ../../../../🔨️modules/🧾️lifecycle/🟦️.ts — `decideLearner`, `decideHandle`, `evolveLearner`
 * @see ../../../../🔨️modules/👁️views/🟦️.ts — `learnerView`, `runView`, `leaderboard`
 * @see ../🧭️session/🟦️.ts — where a command goes to the deputy
 */

import {
  DEFAULT_LIMITS,
  courseViewOf,
  quizIndexEntry,
  decideHandle,
  decideLearner,
  emptyHandleState,
  emptyLearnerState,
  evolveLearner,
  leaderboard,
  localesHeld,
  mergeLocales,
  monolingual,
  learnerView,
  normalizeHandle,
  points,
  runSeed,
  runView,
  sheetOf,
  transcript,
  type Course,
  type CourseView,
  type Command,
  type Decision,
  type HandleView,
  type Hint,
  type Id,
  type Identity,
  type Leaderboard,
  type LeaderboardPeriod,
  type LearnerState,
  type LearnerView,
  type Limits,
  type LoadedQuiz,
  type Quiz,
  type QuizIndexEntry,
  type RunState,
  type RunSummary,
  type RunView,
  type Slug,
  type Timestamp,
} from "@semio-tech/course";

/** 📥️ Where the body of one quiz — its tasks with their solutions — comes from, in the languages asked for: every text of it holds those languages' keys at least. It is fetched when the quiz is in play, so it may fail or be cancelled. */
export type QuizBodySource = (quiz: Slug, locales: readonly string[], signal: AbortSignal) => Promise<Quiz>;

/** 📚️ What a site hands the client so that the device can decide by itself: the course, the index of the quizzes it names in course order (what the course lists of each and its revision), and where a quiz body comes from once the quiz is in play. */
export interface CourseMaterial {
  readonly course: Course;
  readonly quizzes: readonly QuizIndexEntry[];
  readonly locales: readonly string[];
  readonly body: QuizBodySource;
}

/** 📥️ Where a site's {@link CourseMaterial} comes from when it is a chunk of its own: fetched while the client already
 * shows, so the first paint never carries the solutions; the deputy joins the session once it has arrived. */
export type CourseMaterialSource = () => Promise<CourseMaterial>;

/** 🗜️ The material of quizzes held whole, in every language: the index is derived from them and a body is the quiz itself reduced to the languages asked for — what a test, a tool or a site without a build step hands in. */
export function wholeMaterial(course: Course, quizzes: readonly Quiz[], locales: readonly string[] = ["en", "de"]): CourseMaterial {
  return { course, quizzes: quizzes.map(quizIndexEntry), locales, body: async (slug, wanted) => monolingual(quizzes.find((quiz) => quiz.id === slug)!, wanted, locales) };
}

/** 🗃️ What the client holds of its learner: who it is, and the views of it and of its runs. */
export interface HeldLearner {
  readonly learner: Id;
  readonly identity?: Identity;
  readonly view?: LearnerView;
  readonly runs: Readonly<Record<Id, RunView>>;
}

/** 🕰️ The revision of a run whose held sheet is not the one the material deals for its seed: the quiz was revised since. */
export const REVISED = "revised";

/** 🟰️ Whether two JSON values say the same, whatever the order of their keys: a view the proctor sent and one the core
 * built here differ in nothing else. */
function alike(left: unknown, right: unknown): boolean {
  if (left === right) return true;
  if (typeof left !== "object" || typeof right !== "object" || left === null || right === null || Array.isArray(left) !== Array.isArray(right)) return false;
  const [one, other] = [left as Readonly<Record<string, unknown>>, right as Readonly<Record<string, unknown>>];
  const keys = Object.keys(one);
  return keys.length === Object.keys(other).length && keys.every((key) => Object.hasOwn(other, key) && alike(one[key], other[key]));
}

/** 🏛️ The deciders and views of the quiz core over one site's material. */
export class Deputy {
  /** 📖️ The solution-free course of the material: what the client shows until the proctor's own arrives. */
  readonly course: CourseView;
  /** 🌐️ Every language the material's texts come in. */
  readonly locales: readonly string[];
  private readonly material: CourseMaterial;
  private readonly index: Readonly<Record<Slug, QuizIndexEntry>>;
  private readonly bodies = new Map<Slug, { readonly quiz: Quiz; readonly locales: readonly string[] }>();
  private wanted: readonly string[];
  private readonly limits: Limits;

  constructor(material: CourseMaterial, limits: Limits = DEFAULT_LIMITS, wanted: readonly string[] = []) {
    this.material = material;
    this.locales = material.locales;
    this.course = courseViewOf(material.course, material.quizzes.map(({ revision: _revision, ...listed }) => listed));
    this.index = Object.fromEntries(material.quizzes.map((entry) => [entry.id, entry]));
    this.wanted = wanted;
    this.limits = limits;
  }

  /** 🗜️ A deputy that holds every quiz whole, in every language, from the start: what a test or a tool whose documents are all at hand builds, so it decides at once. */
  static whole(course: Course, quizzes: readonly Quiz[], limits: Limits = DEFAULT_LIMITS, locales: readonly string[] = ["en", "de"]): Deputy {
    const deputy = new Deputy(wholeMaterial(course, quizzes, locales), limits);
    for (const quiz of quizzes) deputy.bodies.set(quiz.id, { quiz, locales: localesHeld(quiz, locales) });
    return deputy;
  }

  /** 🗣️ The language the device shows now: a body held without it is fetched anew in it, by {@link Deputy.ensure}. */
  speak(locale: string): void {
    if (!this.wanted.includes(locale)) this.wanted = [...this.wanted, locale];
  }

  /** 🗣️ The languages a body must hold to be held at all. */
  get languages(): readonly string[] {
    return this.wanted;
  }

  /** 🔎️ Whether the quiz is one the material names. */
  knows(quiz: Slug): boolean {
    return Object.hasOwn(this.index, quiz);
  }

  /** 🧳️ Whether the body of `quiz` is held in every language the device shows. */
  holds(quiz: Slug): boolean {
    const held = this.bodies.get(quiz);
    return held !== undefined && this.needed.every((locale) => held.locales.includes(locale));
  }

  private get needed(): readonly string[] {
    return this.wanted.length === 0 ? this.material.locales : this.wanted;
  }

  /** 📥️ Holds the body of `quiz` in the languages the device shows, fetching what is missing and merging it into what is held. Settles at once for a held body, with the abort reason when `signal` aborts. */
  async ensure(quiz: Slug, signal: AbortSignal): Promise<void> {
    signal.throwIfAborted();
    if (!this.knows(quiz) || this.holds(quiz)) return;
    const held = this.bodies.get(quiz);
    const missing = this.needed.filter((locale) => !held?.locales.includes(locale));
    const fetched = await this.material.body(quiz, missing, signal);
    signal.throwIfAborted();
    const merged = held === undefined ? fetched : mergeLocales(held.quiz, fetched, this.material.locales);
    this.bodies.set(quiz, { quiz: merged, locales: localesHeld(merged, this.material.locales) });
  }

  /** 🧩️ The quiz a command acts on once it is decided against `state`: the quiz it starts, or the quiz of its run. */
  quizOf(state: LearnerState, command: Command): Slug | undefined {
    if (command.type === "start-run") return command.quiz;
    const run = "run" in command ? state.runs.find((candidate) => candidate.run === command.run) : undefined;
    return run?.quiz;
  }

  /** 🧱️ What the core's deciders read the quizzes through: a quiz whose body is held whole, any other as its index entry — its id and the ids and kinds of its tasks, which is all a badge rule or a revision check asks of a quiz whose body is not in play. */
  private get loaded(): Readonly<Record<Slug, LoadedQuiz>> {
    return Object.fromEntries(Object.entries(this.index).map(([slug, { revision, ...listed }]) => [slug, { quiz: (this.bodies.get(slug)?.quiz ?? listed) as unknown as Quiz, revision }]));
  }

  private holding(state: LearnerState, run: Id): boolean {
    const found = state.runs.find((candidate) => candidate.run === run);
    return found !== undefined && this.bodies.has(found.quiz);
  }

  /** 🐣️ A learner before any event. */
  readonly empty = emptyLearnerState;

  /** 🔁️ The learner once `event` happened. */
  readonly evolve = evolveLearner;

  /** 🧑‍🎓️ The learner as the held views describe it: every run the learner view lists or a run view holds, in start
   * order — a closed status wins over an open one, a run without a run view counts with the score of its listing —
   * the badges and the identity of the learner view, else the identity the device knows. */
  state(held: HeldLearner): LearnerState {
    const listed = held.view?.learner === held.learner ? held.view : undefined;
    const summaries = new Map((listed?.runs ?? []).map((summary) => [summary.run, summary]));
    const views = Object.values(held.runs).filter((view) => view.learner === held.learner);
    const runs = [...new Set([...summaries.keys(), ...views.map((view) => view.run)])]
      .map((run) => this.run(run, summaries.get(run), views.find((view) => view.run === run)))
      .sort((left, right) => left.startedAt - right.startedAt || (left.run < right.run ? -1 : 1));
    const identity = listed?.identity ?? held.identity;
    return { learner: held.learner, ...(identity === undefined ? {} : { identity }), runs, badges: listed?.badges ?? [] };
  }

  /** ⚖️ Decides `command` at `now` as the proctor would: a registration under a pseudonym or name against a handle
   * nobody holds, everything else against `state`. */
  decide(state: LearnerState, command: Command, now: Timestamp): Decision {
    if (command.type !== "identify-learner" || command.identity.kind === "anonymous") {
      const quiz = this.quizOf(state, command);
      if (quiz !== undefined && this.knows(quiz) && !this.bodies.has(quiz)) throw new Error(`The body of quiz ${quiz} is not held: ensure it before deciding.`);
      return decideLearner(state, command, { now, course: this.material.course, quizzes: this.loaded, limits: this.limits });
    }
    const handle = normalizeHandle(command.identity.handle);
    return handle === undefined ? { rejection: "handle-invalid" } : decideHandle(emptyHandleState(handle.key), command, now);
  }

  /** 👤️ The learner view of `state`; nothing before the learner is registered. */
  learnerView(state: LearnerState): LearnerView | undefined {
    return learnerView(state, this.course);
  }

  /** 🏃️ The view of one run of `state` with the sheet the material deals for its seed. */
  runView(state: LearnerState, run: Id): RunView | undefined {
    return this.holding(state, run) ? runView(state, run, this.loaded) : undefined;
  }

  /** 🔦️ What the device can say about `handle`: its normalized display (the handle as typed when it is outside the
   * policy, which the registration then refuses) and no holder. */
  handle(handle: string): HandleView {
    return { display: normalizeHandle(handle)?.display ?? handle };
  }

  /** 🏆️ The leaderboard of `board` at `now` as far as this device knows: the standing of `state` alone. */
  leaderboard(state: LearnerState, board: { readonly period: LeaderboardPeriod; readonly quiz?: Slug }, now: Timestamp): Leaderboard {
    const own = transcript(state);
    return leaderboard(own === undefined ? [] : [own], this.course, board, now, state.learner);
  }

  /** 💡️ The hints of `run` of `state` as the proctor would give them (none on a closed run or a challenge that does
   * not hint); nothing when the material does not hold its quiz or its held sheet is not the one the material deals. */
  hints(state: LearnerState, run: Id): Readonly<Record<Slug, readonly Hint[]>> | undefined {
    const found = state.runs.find((candidate) => candidate.run === run);
    if (found === undefined || found.revision === REVISED) return undefined;
    return this.holding(state, run) ? runView(state, run, this.loaded)?.hints ?? {} : undefined;
  }

  private run(run: Id, summary: RunSummary | undefined, view: RunView | undefined): RunState {
    const known = (view ?? summary)!;
    const challenge = view?.sheet.challenge ?? summary!.challenge;
    const status = view === undefined || (view.status === "open" && summary !== undefined) ? summary!.status : view.status;
    const seed = view?.sheet.seed ?? runSeed(run);
    const entry = this.knows(known.quiz) ? this.index[known.quiz] : undefined;
    const body = this.bodies.get(known.quiz);
    const current = entry !== undefined && (view === undefined || status !== "open" || body === undefined || alike(monolingual(view.sheet, body.locales, this.material.locales), sheetOf(body.quiz, seed, challenge)));
    const result = view?.result ?? (summary?.score === undefined ? undefined : { quiz: known.quiz, challenge, score: summary.score, points: summary.points ?? points(summary.score, challenge), tasks: [] });
    const submittedAt = view?.submittedAt ?? summary?.submittedAt;
    const answers = view?.answers ?? {};
    return {
      run,
      quiz: known.quiz,
      challenge,
      revision: current ? entry.revision : REVISED,
      seed,
      status,
      answers,
      recorded: Object.keys(answers).length,
      answered: view?.answeredAt ?? {},
      opened: view?.opened ?? {},
      ...(result === undefined ? {} : { result }),
      startedAt: known.startedAt,
      ...(submittedAt === undefined ? {} : { submittedAt }),
    };
  }
}
