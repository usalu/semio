/** 🫡️ What the deputy does on the device: the learner as the held views describe it, the decisions it takes and folds into those views, the hints it tells and the device's own standing on the leaderboard. Without a deputy none of it happens.
 *
 * @see ../../🫡️deputy/🟦️.ts — the deciders on the device
 */

import { challengeRules, localesHeld, mergeLocales, type Command, type Event, type HandleView, type Id, type Identity, type LearnerState } from "@semio-tech/course";
import type { Deputy } from "../../🫡️deputy/🟦️.ts";
import { type Outbox } from "../../📮️outbox/🟦️.ts";
import { type DeputySeat } from "../📋️session-model/🟦️.ts";
import { type CommandVerdict } from "../../🛂️proctor/🟦️.ts";
import { type HeldState } from "../🗃️held-state/🟦️.ts";
import { type Lifecycle } from "../🔌️lifecycle/🟦️.ts";
import { type ProctorLink } from "../📡️proctor-link/🟦️.ts";

//#region 🫡️Deputising
/** 🪖️ The deputy of one session, if it has one yet, working on the held state and the outbox. */
export class Deputising {
  private readonly seat: DeputySeat;
  private readonly state: HeldState;
  private readonly outbox: Outbox;
  private readonly link: ProctorLink;
  private readonly lifecycle: Lifecycle;
  private proctorCourse = false;
  constructor(
    seat: DeputySeat,
    state: HeldState,
    outbox: Outbox,
    link: ProctorLink,
    lifecycle: Lifecycle,
  ) {this.seat = seat;this.state = state;this.outbox = outbox;this.link = link;this.lifecycle = lifecycle;}

  private get deputy(): Deputy | undefined {
    return this.seat.current;
  }

  /** 🙋️ Whether the session has a deputy. */
  get present(): boolean {
    return this.deputy !== undefined;
  }

  /** 📚️ Notes that the proctor's course arrived in this session, so the deputy's no longer stands in for it. */
  courseFromProctor(): void {
    this.proctorCourse = true;
  }

  /** 🪑️ Seats the deputy of material that arrived after the session began: it tells the hints of the runs held and its
   * course, the one this build ships, replaces the one cached by an earlier visit until the proctor's arrives. Does
   * nothing when one sits already. */
  seatDeputy(deputy: Deputy): void {
    if (this.seat.current !== undefined) return;
    this.seat.current = deputy;
    if (!this.proctorCourse) this.state.dispatch({ type: "course-loaded", course: deputy.course }, false);
    this.rehintAll();
    this.state.notify();
  }

  /** 🧳️ Has the deputy hold the bodies of the quizzes of the runs still open on this device, so the hints and the sheet checks of the runs held are the deputy's again; the runs of the proctor's views stay as they are for a body that cannot be fetched. */
  async load(signal: AbortSignal): Promise<void> {
    const open = new Set(Object.values(this.state.read().runs).filter((view) => view.status === "open").map((view) => view.quiz));
    const held = await Promise.all([...open].map((quiz) => this.hold(quiz, signal)));
    if (held.some(Boolean)) {
      this.rehintAll();
      this.state.notify();
    }
  }

  /** 🔦️ Who holds `handle` as the deputy knows it: nobody. */
  handle(handle: string): HandleView {
    return this.deputy!.handle(handle);
  }

  /** 🗃️ The learner `learner` as the held views describe it; a learner this device does not act as has nothing held. */
  held(learner: Id): LearnerState {
    const { learner: acting, learnerView, runs } = this.state.read();
    return acting?.id === learner ? this.deputy!.state({ learner, identity: acting.identity, view: learnerView, runs }) : this.deputy!.empty(learner);
  }

  /** 📥️ Makes `after` — the learner once `events` happened — what the device holds: the view of every run the events
   * touch, with the sheet the learner already sees, and the learner view. */
  fold(after: LearnerState, events: readonly Event[]): void {
    const deputy = this.deputy!;
    for (const run of new Set(events.flatMap((event) => (event.type === "learner-registered" ? [] : [event.run])))) {
      const view = deputy.runView(after, run);
      if (view !== undefined) this.state.dispatch({ type: "run-loaded", view: { ...view, sheet: this.state.read().runs[run]?.sheet ?? view.sheet } });
    }
    const view = deputy.learnerView(after);
    if (view !== undefined) this.state.dispatch({ type: "learner-loaded", view });
  }

  /** 🪪️ Holds a learner the deputy registered: no run yet, the identity the deputy chose. */
  adopted(learner: Id, identity: Identity): void {
    this.fold({ ...this.deputy!.empty(learner), identity }, []);
  }

  /** 🏷️ The deputy's decision of `command`: rejected like the proctor would, or accepted — then the command waits in
   * the outbox and its events are folded into the held views (a registration is folded by whoever adopts the learner).
   * The deputy decides with the body of the quiz the command acts on, which it holds before it decides: a body that
   * cannot be fetched (the device is offline and never held it) leaves the command to the proctor, as `undefined`. */
  async deputise(command: Command, signal: AbortSignal): Promise<CommandVerdict | undefined> {
    const deputy = this.deputy!;
    const before = command.type === "identify-learner" ? deputy.empty(command.learner) : this.held(command.learner);
    const quiz = deputy.quizOf(before, command);
    if (quiz !== undefined && !(await this.hold(quiz, signal))) return undefined;
    const taken = deputy.decide(before, command, this.link.now());
    if ("rejection" in taken) return { kind: "rejected", rejection: taken.rejection };
    this.outbox.enqueue(command);
    if (command.type !== "identify-learner") this.fold(taken.events.reduce(deputy.evolve, before), taken.events);
    return { kind: "accepted", events: taken.events };
  }

  /** 🧳️ Has the deputy hold the body of `quiz` in the language the device shows; false when it cannot be fetched, the abort reason thrown when `signal` aborts. */
  async hold(quiz: string, signal: AbortSignal): Promise<boolean> {
    if (this.deputy === undefined) return false;
    try {
      await this.deputy!.ensure(quiz, signal);
      return true;
    } catch (error) {
      if (signal.aborted) throw error;
      return false;
    }
  }

  /** 🗣️ The device shows `locale` from now on: the deputy holds the bodies it already holds in it too, and every run view held whose sheet lacks it gets it, text by text, from the body — so a switch never leaves a held run without its words. Bodies that cannot be fetched keep their language for now. */
  async speak(locale: string, signal: AbortSignal): Promise<void> {
    const deputy = this.deputy;
    const learner = this.state.learnerId();
    if (deputy === undefined) return;
    deputy.speak(locale);
    if (learner === undefined) return;
    for (const [run, view] of Object.entries(this.state.read().runs)) {
      if (localesHeld(view.sheet, deputy.locales).includes(locale) || !(await this.hold(view.quiz, signal))) continue;
      const fresh = deputy.runView(this.held(learner), run);
      if (fresh !== undefined) this.state.dispatch({ type: "run-loaded", view: { ...view, sheet: mergeLocales(view.sheet, fresh.sheet, deputy.locales) } });
    }
  }

  /** 💡️ Has the deputy tell the hints of `run` anew when it is an open run that hints and they differ from those held —
   * whenever the answers held may have changed. Without a deputy, or for a run whose held sheet the material does not
   * deal, the hints held stay as they are: whatever changed an answer already dropped the hints of its former one. */
  rehint(run: Id, persist = true): void {
    const learner = this.state.learnerId();
    const view = this.state.read().runs[run];
    if (this.deputy === undefined || learner === undefined || view?.status !== "open" || !challengeRules(view.sheet.challenge).hints) return;
    const hints = this.deputy.hints(this.held(learner), run);
    if (hints !== undefined && JSON.stringify(hints) !== JSON.stringify(view.hints ?? {})) this.state.dispatch({ type: "run-hinted", run, hints }, persist);
  }

  /** 💭️ Has the deputy tell the hints of every run held anew. */
  rehintAll(): void {
    for (const run of Object.keys(this.state.read().runs)) this.rehint(run);
  }

  /** 🥈️ Shows the device's own standing on the leaderboard the learner looks at; a standing the proctor sent stays. */
  ownStanding(): void {
    const learner = this.state.learnerId();
    if (this.deputy === undefined || learner === undefined || this.lifecycle.signal.aborted) return;
    this.state.dispatch({ type: "leaderboard-loaded", leaderboard: this.deputy.leaderboard(this.held(learner), this.state.read().board, this.link.now()), at: this.link.now(), local: true });
  }
}
//#endregion 🫡️Deputising
