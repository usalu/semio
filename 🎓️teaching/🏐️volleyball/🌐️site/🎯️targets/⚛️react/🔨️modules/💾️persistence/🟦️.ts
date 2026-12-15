/** 💾️ Local-first persistence of the site: an event-sourced store whose folded state is saved under one versioned key.
 *
 * Commands become events ({@link SiteEvent}); a pure reducer folds them into {@link SiteState}; every event is written through to storage as a `{ version, state }` snapshot and published to subscribers, so the UI is a projection of the event stream.
 * Storage is injected: the browser's `localStorage`, or memory when storage is blocked or full (the store then reports `durable: false` and the UI says so). Another tab's write arrives as a `storage` event and replaces the folded state.
 * Persisted local-only: preferences, the last setup and the rally decisions of the session (the match is replayed from them, so undo is the log minus its last decision). Ephemeral shared: everything in the URL. Ephemeral local-only: playback time, camera, hover.
 *
 * @see ../🗺️routing/🟦️.ts — the ephemeral shared state
 * @see https://developer.mozilla.org/docs/Web/API/Window/storage_event — cross-tab events
 */
import { useSyncExternalStore } from "react";
import { isChoices, type BestOf, type Discipline, type RallyChoices, type RoleId, type Setup } from "../🔌️library/🟦️.ts";
import { LANGUAGES, type Language } from "../🌐️i18n/🟦️.ts";

/** 🔖️ The version of the stored document; a different version is dropped, not migrated. */
export const STORAGE_VERSION = 3;

/** 🔑️ The one key the folded state lives under. */
export const STORAGE_KEY = `semio.volleyball.v${STORAGE_VERSION}`;

/** 🗄️ The storage surface the store needs. */
export interface StorageArea {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** 🧠️ A storage area that lives and dies with the page. */
export function memoryStorage(): StorageArea {
  const items = new Map<string, string>();
  return { getItem: (key) => items.get(key) ?? null, setItem: (key, value) => void items.set(key, value), removeItem: (key) => void items.delete(key) };
}

/** 🌐️ The browser's `localStorage` when it works, else memory. */
export function browserStorage(): { readonly area: StorageArea; readonly durable: boolean } {
  try {
    const probe = `${STORAGE_KEY}.probe`;
    localStorage.setItem(probe, "1");
    localStorage.removeItem(probe);
    return { area: localStorage, durable: true };
  } catch {
    return { area: memoryStorage(), durable: false };
  }
}

/** 🌓️ A colour theme choice. */
export type Theme = "system" | "light" | "dark";
/** 🎞️ Whether animation follows the device, is reduced, or runs fully. */
export type Motion = "system" | "reduced" | "full";
/** 🔆️ Whether contrast follows the device or is raised. */
export type Contrast = "system" | "high";
/** 🔠️ A text size choice. */
export type TextSize = "normal" | "large" | "larger";
/** 📏️ The unit lengths are shown in. */
export type Units = "m" | "ft";
/** ✋️ Which side the thumb controls sit on. */
export type Hand = "right" | "left";
/** 🪟️ How the stage shows the 3D view and the 2D tactics board. */
export type Layout = "auto" | "3d" | "2d" | "split";
/** 🎥️ The seven views of the stage, numbered by their keyboard shortcut. */
export const VIEWS = ["first-person", "third-person", "top", "side", "end-line", "broadcast", "orbit"] as const;
/** 🎥️ One of {@link VIEWS}. */
export type ViewId = (typeof VIEWS)[number];
/** 🐢️ The playback speeds. */
export const SPEEDS = [0.25, 0.5, 1] as const;
/** 🐢️ One of {@link SPEEDS}. */
export type Speed = (typeof SPEEDS)[number];

/** 🎛️ The reader's preferences; `language` stays unset until the reader confirms it. */
export type Preferences = {
  readonly language?: Language;
  readonly theme: Theme;
  readonly motion: Motion;
  readonly contrast: Contrast;
  readonly textSize: TextSize;
  readonly units: Units;
  readonly hand: Hand;
  readonly layout: Layout;
  readonly view: ViewId;
  readonly speed: Speed;
  readonly overlap: boolean;
  readonly ballTrail: boolean;
};

/** 🧾️ A session: the setup and the decisions taken since, oldest first. */
export type Session = { readonly setup: Setup; readonly commands: readonly RallyChoices[] };

/** 🗃️ Everything persisted. */
export type SiteState = { readonly preferences: Preferences; readonly setup: Setup; readonly session: Session | null };

/** 🎬️ Every change the site can undergo. */
export type SiteEvent =
  | { readonly type: "preferences-changed"; readonly patch: Partial<Preferences> }
  | { readonly type: "setup-changed"; readonly setup: Setup }
  | { readonly type: "session-started"; readonly session: Session }
  | { readonly type: "decided"; readonly command: RallyChoices }
  | { readonly type: "undone" }
  | { readonly type: "session-ended" }
  | { readonly type: "everything-cleared" };

/** 🌱️ The setup of a reader who has chosen nothing: indoor, the setter, rotation 1, receiving, one set, and no net height: the reader chooses it. */
export const INITIAL_SETUP: Setup = { discipline: "indoor", net: null, role: "S", rotation: 1, serving: false, bestOf: 1 };

/** 🌱️ The state of a reader who has chosen nothing. */
export const INITIAL_STATE: SiteState = {
  preferences: { theme: "system", motion: "system", contrast: "system", textSize: "normal", units: "m", hand: "right", layout: "auto", view: "broadcast", speed: 1, overlap: false, ballTrail: true },
  setup: INITIAL_SETUP,
  session: null,
};

const THEMES: readonly Theme[] = ["system", "light", "dark"];
const MOTIONS: readonly Motion[] = ["system", "reduced", "full"];
const TEXT_SIZES: readonly TextSize[] = ["normal", "large", "larger"];
const LAYOUTS: readonly Layout[] = ["auto", "3d", "2d", "split"];
const oneOf = <T extends string>(options: readonly T[], value: unknown, fallback: T): T => (options as readonly unknown[]).includes(value) ? (value as T) : fallback;

/** 🧹️ A preferences record with every member valid; unknown values fall back to their defaults. */
export function sanitizePreferences(raw: unknown): Preferences {
  const input = (typeof raw === "object" && raw !== null ? raw : {}) as Record<string, unknown>;
  const base = INITIAL_STATE.preferences;
  const language = LANGUAGES.find((candidate) => candidate === input.language);
  return {
    ...(language === undefined ? {} : { language }),
    theme: oneOf(THEMES, input.theme, base.theme),
    motion: oneOf(MOTIONS, input.motion, base.motion),
    contrast: oneOf(["system", "high"], input.contrast, base.contrast),
    textSize: oneOf(TEXT_SIZES, input.textSize, base.textSize),
    units: oneOf(["m", "ft"], input.units, base.units),
    hand: oneOf(["right", "left"], input.hand, base.hand),
    layout: oneOf(LAYOUTS, input.layout, base.layout),
    view: oneOf(VIEWS, input.view, base.view),
    speed: ((SPEEDS as readonly unknown[]).includes(input.speed) ? input.speed : base.speed) as Speed,
    overlap: typeof input.overlap === "boolean" ? input.overlap : base.overlap,
    ballTrail: typeof input.ballTrail === "boolean" ? input.ballTrail : base.ballTrail,
  };
}

const ROLES: readonly RoleId[] = ["S", "OPP", "OH1", "OH2", "MB1", "MB2", "L", "P1", "P2"];

/** 🧹️ A setup with every member valid. */
export function sanitizeSetup(raw: unknown): Setup {
  const input = (typeof raw === "object" && raw !== null ? raw : {}) as Record<string, unknown>;
  const discipline: Discipline = input.discipline === "beach" ? "beach" : "indoor";
  const fallback = discipline === "beach" ? "P1" : "S";
  const role = oneOf(ROLES, input.role, fallback);
  const beach = role === "P1" || role === "P2";
  const rotation = Number.isInteger(input.rotation) && (input.rotation as number) >= 1 && (input.rotation as number) <= (discipline === "beach" ? 2 : 6) ? (input.rotation as number) : 1;
  const bestOf: BestOf = input.bestOf === 3 || input.bestOf === 5 ? input.bestOf : 1;
  const net = input.net === "men" || input.net === "women" ? input.net : null;
  return { discipline, net, role: beach === (discipline === "beach") ? role : fallback, rotation: rotation as Setup["rotation"], serving: input.serving === true, bestOf };
}


function sanitizeSession(raw: unknown): Session | null {
  if (typeof raw !== "object" || raw === null) return null;
  const { setup, commands } = raw as { setup?: unknown; commands?: unknown };
  const clean = sanitizeSetup(setup);
  return Array.isArray(commands) && clean.net !== null ? { setup: clean, commands: commands.filter(isChoices) } : null;
}

/** 🧹️ A folded state read from storage, every member valid. */
export function sanitizeState(raw: unknown): SiteState {
  const input = (typeof raw === "object" && raw !== null ? raw : {}) as Record<string, unknown>;
  return { preferences: sanitizePreferences(input.preferences), setup: sanitizeSetup(input.setup), session: sanitizeSession(input.session) };
}

/** 🧮️ The pure reducer: the state after one event. */
export function reduce(state: SiteState, event: SiteEvent): SiteState {
  switch (event.type) {
    case "preferences-changed":
      return { ...state, preferences: sanitizePreferences({ ...state.preferences, ...event.patch }) };
    case "setup-changed":
      return { ...state, setup: sanitizeSetup(event.setup) };
    case "session-started":
      return { ...state, setup: sanitizeSetup(event.session.setup), session: { setup: sanitizeSetup(event.session.setup), commands: event.session.commands.filter(isChoices) } };
    case "decided":
      return state.session === null ? state : { ...state, session: { ...state.session, commands: [...state.session.commands, event.command] } };
    case "undone":
      return state.session === null ? state : { ...state, session: { ...state.session, commands: state.session.commands.slice(0, -1) } };
    case "session-ended":
      return { ...state, session: null };
    case "everything-cleared":
      return INITIAL_STATE;
  }
}

/** 🏪️ The event-sourced store: dispatch an event, read the folded state, subscribe to changes. */
export class SiteStore {
  #state: SiteState;
  #mode: "durable" | "volatile";
  readonly #listeners = new Set<() => void>();
  readonly #log: SiteEvent[] = [];
  readonly storage: StorageArea;
  constructor(storage: StorageArea, durable: boolean) {
    this.storage = storage;
    this.#mode = durable ? "durable" : "volatile";
    this.#state = this.#read() ?? INITIAL_STATE;
  }
  #read(): SiteState | null {
    try {
      const text = this.storage.getItem(STORAGE_KEY);
      if (text === null) return null;
      const stored = JSON.parse(text) as { version?: number; state?: unknown };
      return stored.version === STORAGE_VERSION ? sanitizeState(stored.state) : null;
    } catch {
      return null;
    }
  }
  get mode(): "durable" | "volatile" {
    return this.#mode;
  }
  get events(): readonly SiteEvent[] {
    return this.#log;
  }
  getSnapshot = (): SiteState => this.#state;
  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };
  dispatch(event: SiteEvent): void {
    this.#log.push(event);
    this.#set(reduce(this.#state, event), event.type === "everything-cleared");
  }
  #set(state: SiteState, clear: boolean): void {
    this.#state = state;
    try {
      if (clear) this.storage.removeItem(STORAGE_KEY);
      else this.storage.setItem(STORAGE_KEY, JSON.stringify({ version: STORAGE_VERSION, state }));
    } catch {
      this.#mode = "volatile";
    }
    for (const listener of this.#listeners) listener();
  }
  watch(target: Pick<Window, "addEventListener" | "removeEventListener">): () => void {
    const onStorage = (event: Event): void => {
      const change = event as StorageEvent;
      if (change.key !== null && change.key !== STORAGE_KEY) return;
      this.#state = this.#read() ?? INITIAL_STATE;
      for (const listener of this.#listeners) listener();
    };
    target.addEventListener("storage", onStorage);
    return () => target.removeEventListener("storage", onStorage);
  }
}

/** 🪝️ The folded state of a store, re-rendering on every event. */
export function useSiteState(store: SiteStore): SiteState {
  return useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);
}
