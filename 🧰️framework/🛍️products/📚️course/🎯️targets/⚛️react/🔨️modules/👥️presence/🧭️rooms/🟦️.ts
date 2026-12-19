/** 🧭️ The presence rooms of the quiz client: who stands where and what they draft, per page and task, and the watch over the rooms of the home pages. */

import { presenceSocketUrl } from "@semio-tech/framework-server";
import { cursorProblem, presenceProblem, roomScope, rosterScope, thinkingProblem, thinkingScope, type Anchor, type Cursor, type CursorState, type Place, type PresenceState, type ThinkingState } from "@semio-tech/course";
import { THINKING_SUFFIX, type CoursePresenceInput, type CoursePresenceOptions, type CoursePresenceSnapshot, type PresenceChannel, type WatchedState } from "../🧭️places/🟦️.ts";
import { browserPresenceConnect, MAX_WATCHED_ROOMS, type PresenceConnect, PresenceRoom, type PresenceRoomOptions, type RoomSnapshot, THINKING_FRAME_INTERVAL_MS } from "../🔌️socket/🟦️.ts";

//#region 🧭️Rooms
export { THINKING_SUFFIX, presenceDrafts, presencePlace, sheetItemLabels, type CoursePresenceInput, type CoursePresenceOptions, type CoursePresenceSnapshot, type PresenceChannel, type PresenceDrafts, type PresencePlace, type PresenceSelf, type WatchedState } from "../🧭️places/🟦️.ts";

const parsePresence = (state: unknown): PresenceState | undefined => (presenceProblem(state) === undefined ? (state as PresenceState) : undefined);
const parseCursor = (state: unknown): CursorState | undefined => (cursorProblem(state) === undefined ? (state as CursorState) : undefined);
const parseThinking = (state: unknown): ThinkingState | undefined => (thinkingProblem(state) === undefined ? (state as ThinkingState) : undefined);
const parseWatched = (scope: string, state: unknown): WatchedState | undefined => (scope.endsWith(THINKING_SUFFIX) ? parseThinking(state) : parseCursor(state));

/** 🏠️ The rooms home watches besides the one it joined: the room of every page behind the cards (introduction,
 * leaderboard, badges, learner, preferences, every quiz) and every quiz's thinking room, at most {@link MAX_WATCHED_ROOMS}. */
export function homeWatchScopes(course: string, quizzes: readonly string[], joined: string | undefined): readonly string[] {
  const pages: readonly Place[] = [{ screen: "introduction" }, { screen: "leaderboard" }, { screen: "badges" }, { screen: "learner" }, { screen: "preferences" }];
  const scopes = [...pages.map((place) => roomScope(course, place)!), ...quizzes.map((quiz) => roomScope(course, { screen: "quiz", quiz })!), ...quizzes.map((quiz) => thinkingScope(course, quiz))];
  return scopes.filter((scope) => scope !== joined).slice(0, MAX_WATCHED_ROOMS);
}

type Joined<S, W = never> = { readonly scope: string; readonly room: PresenceRoom<S, W>; readonly off: () => void };

/** 👥️ The client's presence: the roster room while a learner is identified, the room of its place while that place has
 * one (watching the rooms of the pages behind the cards while on home), the thinking room of the open run on screen,
 * its presence state, its drafts, and its cursor, keyboard focus and drag in the place's room. Feed it with
 * {@link update}, {@link point}, {@link focusOn} and {@link drag}; read the rooms through {@link subscribe}/{@link getSnapshot}. */
export class CoursePresence implements PresenceChannel {
  private readonly listeners = new Set<() => void>();
  private snapshot: CoursePresenceSnapshot = { tag: undefined, roster: undefined, room: undefined, thinking: undefined, scopes: { room: undefined, thinking: undefined } };
  private roster: Joined<PresenceState> | undefined;
  private room: Joined<CursorState, WatchedState> | undefined;
  private thinking: Joined<ThinkingState> | undefined;
  private tag: string | undefined;
  private place: Place | undefined;
  private home: string | undefined;
  private cursor: Cursor | undefined;
  private focus: Anchor | undefined;
  private dragged: string | undefined;

  private readonly options: CoursePresenceOptions;
  constructor(options: CoursePresenceOptions) {this.options=options;}

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  readonly getSnapshot = (): CoursePresenceSnapshot => this.snapshot;

  /** 🔄️ Joins, switches or leaves rooms for `input`, sets what the place's room watches and shares the presence state
   * and drafts it implies. */
  update(input: CoursePresenceInput): void {
    const { course, self, at, active, drafts, view } = input;
    const rosterKey = course !== undefined && self !== undefined ? rosterScope(course) : undefined;
    const roomKey = rosterKey !== undefined && at?.room === true ? roomScope(course!, at.place) : undefined;
    const thinkingKey = rosterKey !== undefined && drafts !== undefined ? thinkingScope(course!, drafts.quiz) : undefined;
    const home = at?.place.screen === "home" ? input.homeRoute ?? view?.home : undefined;
    if (this.room?.scope !== roomKey || this.tag !== self?.tag || this.place?.screen !== at?.place.screen || this.place?.quiz !== at?.place.quiz || this.place?.task !== at?.place.task || this.home !== home) {
      this.cursor = undefined;
      this.focus = undefined;
      this.dragged = undefined;
    }
    this.tag = self?.tag;
    this.place = at?.place;
    this.home = home;
    if (this.roster?.scope !== rosterKey) this.roster = this.replace(this.roster, rosterKey, "course", { parse: parsePresence });
    if (this.room?.scope !== roomKey) this.room = this.replace(this.room, roomKey, at?.place.screen ?? "course", { parse: parseCursor, parseWatched });
    if (this.thinking?.scope !== thinkingKey) this.thinking = this.replace(this.thinking, thinkingKey, "thinking", { parse: parseThinking, intervalMs: THINKING_FRAME_INTERVAL_MS });
    if (this.roster !== undefined && self !== undefined && at !== undefined) this.roster.room.publish({ tag: self.tag, identity: self.identity, place: at.place, active, ...(view === undefined ? {} : { view }) });
    if (this.room !== undefined) this.room.room.watch(input.home === true && course !== undefined ? homeWatchScopes(course, input.quizzes ?? [], roomKey) : []);
    if (this.thinking !== undefined && self !== undefined && drafts !== undefined) this.thinking.room.publish({ tag: self.tag, answers: drafts.answers });
    this.shareCursor();
    this.refresh();
  }

  /** 🖱️ Shares the pointer position (`undefined`: not over an anchor). */
  point(cursor: Cursor | undefined): void {
    if (cursor?.anchor === this.cursor?.anchor && cursor?.x === this.cursor?.x && cursor?.y === this.cursor?.y) return;
    this.cursor = cursor;
    this.shareCursor();
  }

  /** ⌨️ Shares the anchor keyboard focus is in (`undefined`: none, or not the keyboard). */
  focusOn(anchor: Anchor | undefined): void {
    if (anchor === this.focus) return;
    this.focus = anchor;
    this.shareCursor();
  }

  /** 🤏️ Shares the item being dragged (`undefined`: none). */
  drag(item: string | undefined): void {
    if (item === this.dragged) return;
    this.dragged = item;
    this.shareCursor();
  }

  /** 👋️ Leaves every room. */
  stop(): void {
    this.roster = this.replace(this.roster, undefined, "course", { parse: parsePresence });
    this.room = this.replace(this.room, undefined, "course", { parse: parseCursor, parseWatched });
    this.thinking = this.replace(this.thinking, undefined, "thinking", { parse: parseThinking });
    this.tag = undefined;
    this.place = undefined;
    this.home = undefined;
    this.cursor = undefined;
    this.focus = undefined;
    this.dragged = undefined;
    this.refresh();
  }

  private shareCursor(): void {
    if (this.room === undefined || this.tag === undefined) return;
    this.room.room.publish({
      tag: this.tag,
      ...(this.place === undefined ? {} : { place: this.place }),
      ...(this.home === undefined ? {} : { home: this.home }),
      ...(this.cursor === undefined ? {} : { cursor: this.cursor }),
      ...(this.focus === undefined ? {} : { focus: this.focus }),
      ...(this.dragged === undefined ? {} : { drag: { item: this.dragged } }),
    });
  }

  private replace<S, W = never>(current: Joined<S, W> | undefined, scope: string | undefined, surface: string, options: Pick<PresenceRoomOptions<S, W>, "parse" | "parseWatched" | "intervalMs">): Joined<S, W> | undefined {
    current?.off();
    current?.room.stop();
    if (scope === undefined) return undefined;
    const base = this.options.proctor === "" && typeof window !== "undefined" ? window.location.origin : this.options.proctor;
    const room = new PresenceRoom<S, W>({ ...options, url: presenceSocketUrl(base, scope, surface), connect: this.options.connect ?? browserPresenceConnect, timing: this.options.timing, random: this.options.random });
    const off = room.subscribe(() => this.refresh());
    room.start();
    return { scope, room, off };
  }

  private refresh(): void {
    const roster = this.roster?.room.getSnapshot();
    const room = this.room?.room.getSnapshot();
    const thinking = this.thinking?.room.getSnapshot();
    const previous = this.snapshot;
    if (previous.tag === this.tag && previous.place === this.place && previous.home === this.home && previous.roster === roster && previous.room === room && previous.thinking === thinking && previous.scopes.room === this.room?.scope && previous.scopes.thinking === this.thinking?.scope) return;
    this.snapshot = { tag: this.tag, place: this.place, home: this.home, roster, room, thinking, scopes: { room: this.room?.scope, thinking: this.thinking?.scope } };
    for (const listener of this.listeners) listener();
  }
}
//#endregion 🧭️Rooms
