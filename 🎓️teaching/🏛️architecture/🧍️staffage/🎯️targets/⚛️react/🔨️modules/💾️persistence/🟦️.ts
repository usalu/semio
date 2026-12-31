/** 💾️ Local-first archive events: an atomic IndexedDB checkpoint and bounded event tail, with an optimistic in-memory projection.
 *
 * Browser tabs serialize events in transaction commit order. Local edits render immediately, remain volatile until committed, and retry after failures. A folded localStorage projection bootstraps the interface and signals other tabs; IndexedDB is authoritative once initialized.
 *
 * @see ./🗄️journal/🟦️.ts — transactional checkpoint and retained event tail
 * @see https://developer.mozilla.org/docs/Web/API/IndexedDB_API — browser transactions
 */
import { useSyncExternalStore } from "react";
import { IndexedJournal, memoryJournal, type ArchiveJournal, type JournalHead } from "./🗄️journal/🟦️.ts";
import { PLANAR_VIEWPOINTS, STYLE_IDS } from "@teaching/staffage";
import type { Language, Slug, StyleId, Text, View, PlanarViewpoint } from "@teaching/staffage";
import { isLanguage } from "../🌐️i18n/🟦️.ts";
import { sanitizeConditions, type Conditions } from "../🌍️conditions/🟦️.ts";
import { DEFAULT_CAMERA, isCameraPreset, type CameraPresetName } from "../🧊️spatial/📷️camera/🟦️.ts";

/** 🔖️ The version of the stored document; a different version is dropped, not migrated. */
export const STORAGE_VERSION = 1;

/** 🔑️ The key for the materialized projection of durable events. */
export const STORAGE_KEY = `semio.staffage.v${STORAGE_VERSION}`;

/** 🗄️ The storage surface the store needs. */
export interface StorageArea {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
  readonly length?: number;
  key?(index: number): string | null;
  readonly journal?: ArchiveJournal;
  broadcast?(): void;
  listen?(listener: () => void): () => void;
}

/** 🧠️ A storage area that lives and dies with the page. */
export function memoryStorage(): StorageArea & { readonly length: number; key(index: number): string | null; readonly journal: ReturnType<typeof memoryJournal> } {
  const items = new Map<string, string>(), keys: string[] = [];
  const journal = memoryJournal(reduce);
  return { journal, get length() { return keys.length; }, key: (index) => keys[index] ?? null, getItem: (key) => items.get(key) ?? null, setItem: (key, value) => { if (!items.has(key)) keys.push(key); items.set(key, value); }, removeItem: (key) => { if (items.delete(key)) keys.splice(keys.indexOf(key), 1); } };
}

/** 🌐️ The browser's `localStorage`, accessed on each operation so blocked storage can recover. */
export function browserStorage(): { readonly area: StorageArea; readonly durable: boolean } {
  let channel: BroadcastChannel | undefined;
  const area: StorageArea = {
    journal: new IndexedJournal(STORAGE_KEY, reduce),
    get length() { return localStorage.length; }, key: (index) => localStorage.key(index), getItem: (key) => localStorage.getItem(key), setItem: (key, value) => localStorage.setItem(key, value), removeItem: (key) => localStorage.removeItem(key),
    broadcast: () => { try { channel?.postMessage("changed"); } catch {} },
    listen: (listener) => { if (typeof BroadcastChannel === "undefined") return () => undefined; try { channel = new BroadcastChannel(STORAGE_KEY); channel.addEventListener("message", listener); return () => { channel?.removeEventListener("message", listener); channel?.close(); channel = undefined; }; } catch { return () => undefined; } },
  };
  return { area, durable: true };
}

/** 🌓️ A colour theme choice. */
export type Theme = "system" | "light" | "dark";

/** 🎞️ Whether animation follows the device, is reduced, or runs fully. */
export type Motion = "system" | "reduced" | "full";

/** 🔠️ A text size choice. */
export type TextSize = "normal" | "large";

/** 🎛️ The reader's preferences; `language` stays unset until the reader or the browser's list decides. */
export type Preferences = { readonly language?: Language; readonly theme: Theme; readonly motion: Motion; readonly textSize: TextSize; readonly playful: boolean; readonly previewViewpoint: PlanarViewpoint; readonly conditions?: Conditions | null; readonly seasonAir?: boolean };

/** 🖼️ The ground of the playground. */
export const BACKGROUNDS = ["paper", "dark", "light", "transparent"] as const;

/** 📤️ One of {@link BACKGROUNDS}. */
export type Background = (typeof BACKGROUNDS)[number];

/** 🎯️ What a placed or compared figure shows: a static pose, or a clip with a phase offset in seconds. */
export type Selection = { readonly kind: "pose"; readonly pose: Slug } | { readonly kind: "clip"; readonly clip: Slug };

/** 🔭️ The viewpoints of the section playground: the side elevation and the front elevation; the plan and the 3D model have playgrounds of their own. */
export const SECTION_VIEWPOINTS = ["elevation", "front"] as const;

/** 📤️ One of {@link SECTION_VIEWPOINTS}. */
export type SectionViewpoint = (typeof SECTION_VIEWPOINTS)[number];

/** 🎞️ How one placement plays on the shared timeline: `startS` where its window begins, `durationS` how long the window lasts (`null` = to the end of the timeline), `speed` the clip seconds per timeline second, `loop` whether the clip repeats inside the window (else it holds its last frame), `holdS` a clip time the placement is paused at (`null` = it plays). */
export type Track = { readonly startS: number; readonly durationS: number | null; readonly speed: number; readonly loop: boolean; readonly holdS: number | null };

/** 🌱️ A placement that plays from the start of the timeline to its end, at normal speed, looping. */
export const TRACK_DEFAULTS: Track = { startS: 0, durationS: null, speed: 1, loop: true, holdS: null };

/** 🎚️ The bounds of the track values. */
export const TRACK_LIMITS = { speed: { min: 0.05, max: 8 }, durationS: { min: 0.1, max: 3600 }, startS: { max: 3600 } } as const;

/** 📍️ One asset in the shared scene: `xM` metres ahead from the left end of the ground, `zM` metres sideways from the middle (the asset's left is +), `yawDeg` its turn about the vertical axis, `pick` its pose or clip, `offsetS` the clip time its window starts at, and the {@link Track} that plays it. Every playground projects this one position and this one state. */
export type Placement = Track & { readonly id: string; readonly asset: Slug; readonly xM: number; readonly zM: number; readonly yawDeg: number; readonly pick: Selection | null; readonly offsetS: number; readonly mirrored: boolean; readonly autoTiming?: boolean; readonly speedMS?: number; readonly holdRouteS?: number; readonly facing?: "automatic" | "forward" | "backward"; readonly phases?: readonly { readonly at: number; readonly clip: Slug; readonly facing?: "automatic" | "forward" | "backward" }[]; readonly dwells?: readonly { readonly at: number; readonly clip: Slug; readonly durationS: number | null }[]; readonly path?: readonly { readonly xM: number; readonly zM: number }[] };

/** 🧪️ The shared scene of the three playgrounds: scale, representation and ground (`lengthM` ahead, `depthM` sideways), the section viewpoint, the 3D camera, the style of the 3D model, the timeline length (`null` = the longest window), and the placements. */
export type Playground = { readonly scale: number; readonly view: View; readonly viewpoint: SectionViewpoint; readonly camera: CameraPresetName; readonly style: StyleId; readonly background: Background; readonly lengthM: number; readonly depthM: number; readonly timelineS: number | null; readonly placements: readonly Placement[] };

/** 📚️ A collection the reader saved. */
export type SavedCollection = { readonly id: string; readonly name: string; readonly assets: readonly Slug[] };

/** 🗃️ Everything persisted. */
export type ArchiveState = { readonly preferences: Preferences; readonly favorites: readonly Slug[]; readonly collections: readonly SavedCollection[]; readonly playground: Playground; readonly linkedRecovery?: { readonly before: Playground; readonly after: Playground; readonly undone: boolean } };

/** 🎬️ Every change the archive can undergo. */
export type ArchiveEvent =
  | { readonly type: "preferences-changed"; readonly patch: Partial<Preferences> }
  | { readonly type: "language-cleared" }
  | { readonly type: "favorite-added"; readonly asset: Slug }
  | { readonly type: "favorite-removed"; readonly asset: Slug }
  | { readonly type: "collection-saved"; readonly collection: SavedCollection }
  | { readonly type: "collection-removed"; readonly id: string }
  | { readonly type: "playground-configured"; readonly patch: Partial<Pick<Playground, "scale" | "view" | "viewpoint" | "camera" | "style" | "background" | "lengthM" | "depthM" | "timelineS">> }
  | { readonly type: "placement-added"; readonly placement: Placement }
  | { readonly type: "placement-changed"; readonly id: string; readonly patch: Partial<Omit<Placement, "id">> }
  | { readonly type: "placement-duplicated"; readonly id: string; readonly newId: string }
  | { readonly type: "placement-removed"; readonly id: string }
  | { readonly type: "playground-cleared" }
  | { readonly type: "playground-replaced"; readonly playground: Playground; readonly expected: Playground }
  | { readonly type: "linked-playground-accepted"; readonly playground: Playground }
  | { readonly type: "linked-playground-undone"; readonly expected: Playground }
  | { readonly type: "linked-playground-redone"; readonly expected: Playground }
  | { readonly type: "linked-playground-recovered"; readonly expected: Playground }
  | { readonly type: "everything-cleared" };

/** 📏️ The largest ground side in metres: one row of the widest collection (single-family houses, about 265 m) fits. */
export const MAX_GROUND_M = 1000;

/** 📏️ The playground's default ground length in metres. */
export const DEFAULT_LENGTH_M = 24;

/** 📏️ The playground's default ground depth in metres. */
export const DEFAULT_DEPTH_M = 12;

/** 🌱️ The state of a reader who has chosen nothing. */
export const INITIAL_STATE: ArchiveState = {
  preferences: { theme: "system", motion: "system", textSize: "normal", playful: true, previewViewpoint: "elevation" },
  favorites: [],
  collections: [],
  playground: { scale: 100, view: "dark-line", viewpoint: "elevation", camera: DEFAULT_CAMERA, style: "realistic", background: "paper", lengthM: DEFAULT_LENGTH_M, depthM: DEFAULT_DEPTH_M, timelineS: null, placements: [] },
};

function clampZ(playground: Pick<Playground, "depthM">, zM: number): number {
  return Math.min(Math.max(zM, -playground.depthM / 2), playground.depthM / 2);
}

const within = (value: number, low: number, high: number): number => Math.min(Math.max(value, low), high);

/** 🎞️ A track with every member inside its bounds. */
export function clampTrack(track: Track): Track {
  return {
    startS: within(track.startS, 0, TRACK_LIMITS.startS.max),
    durationS: track.durationS === null ? null : within(track.durationS, TRACK_LIMITS.durationS.min, TRACK_LIMITS.durationS.max),
    speed: within(track.speed, TRACK_LIMITS.speed.min, TRACK_LIMITS.speed.max),
    loop: track.loop,
    holdS: track.holdS === null ? null : Math.max(0, track.holdS),
  };
}

/** ⏲️ The length of the timeline when the reader sets it, inside its bounds. */
export const clampTimeline = (timelineS: number | null): number | null => (timelineS === null ? null : within(timelineS, 1, 3600));

/** 🔄️ A yaw wrapped to -180 to 180 degrees. */
export const wrapYaw = (yawDeg: number): number => ((((yawDeg + 180) % 360) + 360) % 360) - 180;

function clampX(playground: Playground, xM: number): number {
  return Math.min(Math.max(xM, 0), playground.lengthM);
}

/** ⚖️ Compare compositions independently of object property insertion order. */
export function samePlayground(left: Playground, right: Playground): boolean {
  const canonical = (value: Playground): string => JSON.stringify(value, (_key, item) => item !== null && typeof item === "object" && !Array.isArray(item) ? Object.fromEntries(Object.entries(item).sort(([a], [b]) => a.localeCompare(b))) : item);
  return canonical(left) === canonical(right);
}

/** 🧮️ Folds one event into the state; pure and total. */
export function reduce(state: ArchiveState, event: ArchiveEvent): ArchiveState {
  const { playground } = state;
  switch (event.type) {
    case "preferences-changed":
      return { ...state, preferences: { ...state.preferences, ...event.patch } };
    case "language-cleared": {
      const { language: _language, ...rest } = state.preferences;
      return { ...state, preferences: rest };
    }
    case "favorite-added":
      return state.favorites.includes(event.asset) ? state : { ...state, favorites: [...state.favorites, event.asset] };
    case "favorite-removed":
      return { ...state, favorites: state.favorites.filter((asset) => asset !== event.asset) };
    case "collection-saved":
      return { ...state, collections: [...state.collections.filter((collection) => collection.id !== event.collection.id), event.collection] };
    case "collection-removed":
      return { ...state, collections: state.collections.filter((collection) => collection.id !== event.id) };
    case "playground-configured": {
      const next = { ...playground, ...event.patch, timelineS: clampTimeline(event.patch.timelineS === undefined ? playground.timelineS : event.patch.timelineS) };
      return { ...state, playground: { ...next, placements: next.placements.map((placement) => ({ ...placement, xM: clampX(next, placement.xM), zM: clampZ(next, placement.zM), ...(placement.path === undefined ? {} : { path: placement.path.map((point) => ({ xM: clampX(next, point.xM), zM: clampZ(next, point.zM) })) }) })) } };
    }
    case "placement-added":
      return { ...state, playground: { ...playground, placements: [...playground.placements, { ...event.placement, ...clampTrack(event.placement), xM: clampX(playground, event.placement.xM), zM: clampZ(playground, event.placement.zM), yawDeg: wrapYaw(event.placement.yawDeg) }] } };
    case "placement-changed":
      return { ...state, playground: { ...playground, placements: playground.placements.map((placement) => (placement.id === event.id ? { ...placement, ...event.patch, ...clampTrack({ ...placement, ...event.patch }), xM: clampX(playground, event.patch.xM ?? placement.xM), zM: clampZ(playground, event.patch.zM ?? placement.zM), yawDeg: wrapYaw(event.patch.yawDeg ?? placement.yawDeg), ...((event.patch.path ?? placement.path) === undefined ? {} : { path: (event.patch.path ?? placement.path)!.map((point) => ({ xM: clampX(playground, point.xM), zM: clampZ(playground, point.zM) })) }) } : placement)) } };
    case "placement-duplicated": {
      const source = playground.placements.find((placement) => placement.id === event.id);
      if (source === undefined) return state;
      const dx = Math.min(0.6, playground.lengthM - Math.max(source.xM, ...(source.path ?? []).map((point) => point.xM)));
      return { ...state, playground: { ...playground, placements: [...playground.placements, { ...source, id: event.newId, xM: source.xM + dx, ...(source.path === undefined ? {} : { path: source.path.map((point) => ({ ...point, xM: point.xM + dx })) }) }] } };
    }
    case "placement-removed":
      return { ...state, playground: { ...playground, placements: playground.placements.filter((placement) => placement.id !== event.id) } };
    case "playground-cleared":
      return { ...state, playground: { ...playground, placements: [] } };
    case "playground-replaced":
      return samePlayground(playground, event.expected) ? { ...state, playground: event.playground } : state;
    case "linked-playground-accepted":
      return { ...state, playground: event.playground, linkedRecovery: { before: playground, after: event.playground, undone: false } };
    case "linked-playground-undone":
      return state.linkedRecovery && !state.linkedRecovery.undone && samePlayground(playground, event.expected) && samePlayground(playground, state.linkedRecovery.after)
        ? { ...state, playground: state.linkedRecovery.before, linkedRecovery: { ...state.linkedRecovery, undone: true } } : state;
    case "linked-playground-redone":
      return state.linkedRecovery && state.linkedRecovery.undone && samePlayground(playground, event.expected) && samePlayground(playground, state.linkedRecovery.before)
        ? { ...state, playground: state.linkedRecovery.after, linkedRecovery: { ...state.linkedRecovery, undone: false } } : state;
    case "linked-playground-recovered":
      return state.linkedRecovery && !state.linkedRecovery.undone && samePlayground(playground, event.expected)
        ? { ...state, playground: state.linkedRecovery.before, linkedRecovery: { ...state.linkedRecovery, after: playground, undone: true } } : state;
    case "everything-cleared":
      return INITIAL_STATE;
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const isSlug = (value: unknown): value is Slug => typeof value === "string" && /^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(value);
const finite = (value: unknown, fallback: number): number => (typeof value === "number" && Number.isFinite(value) ? value : fallback);
const oneOf = <T extends string>(value: unknown, options: readonly T[], fallback: T): T => (typeof value === "string" && (options as readonly string[]).includes(value) ? (value as T) : fallback);

function sanitizePick(value: unknown): Selection | null {
  if (!isRecord(value)) return null;
  if (value.kind === "pose" && isSlug(value.pose)) return { kind: "pose", pose: value.pose };
  if (value.kind === "clip" && isSlug(value.clip)) return { kind: "clip", clip: value.clip };
  return null;
}

/** 🧼️ Reads a stored document defensively: unknown versions and malformed members fall back to the initial state, nothing throws. */
export function sanitize(value: unknown, views: readonly View[]): ArchiveState {
  if (!isRecord(value) || value.version !== STORAGE_VERSION || !isRecord(value.state)) return INITIAL_STATE;
  const { preferences, favorites, collections, playground, linkedRecovery } = value.state;
  const prefs = isRecord(preferences) ? preferences : {};
  const ground = isRecord(playground) ? playground : {};
  const lengthM = Math.min(Math.max(finite(ground.lengthM, DEFAULT_LENGTH_M), 4), MAX_GROUND_M);
  const depthM = Math.min(Math.max(finite(ground.depthM, DEFAULT_DEPTH_M), 2), MAX_GROUND_M);
  return {
    preferences: {
      ...(isLanguage(prefs.language) ? { language: prefs.language } : {}),
      theme: oneOf(prefs.theme, ["system", "light", "dark"], "system"),
      motion: oneOf(prefs.motion, ["system", "reduced", "full"], "system"),
      textSize: oneOf(prefs.textSize, ["normal", "large"], "normal"),
      playful: prefs.playful !== false,
      previewViewpoint: oneOf(prefs.previewViewpoint, PLANAR_VIEWPOINTS, "elevation"),
      ...(sanitizeConditions(prefs.conditions) === null ? {} : { conditions: sanitizeConditions(prefs.conditions) }),
      ...(prefs.seasonAir === true ? { seasonAir: true } : {}),
    },
    ...(isRecord(linkedRecovery) && isRecord(linkedRecovery.before) && isRecord(linkedRecovery.after) && typeof linkedRecovery.undone === "boolean" ? { linkedRecovery: { before: sanitize({ version: STORAGE_VERSION, state: { playground: linkedRecovery.before } }, views).playground, after: sanitize({ version: STORAGE_VERSION, state: { playground: linkedRecovery.after } }, views).playground, undone: linkedRecovery.undone } } : {}),
    favorites: Array.isArray(favorites) ? [...new Set(favorites.filter(isSlug))] : [],
    collections: Array.isArray(collections)
      ? collections.flatMap((item) => (isRecord(item) && typeof item.id === "string" && typeof item.name === "string" && Array.isArray(item.assets) ? [{ id: item.id, name: item.name, assets: item.assets.filter(isSlug) }] : []))
      : [],
    playground: {
      scale: Math.max(1, finite(ground.scale, 100)),
      view: oneOf(ground.view, views, "dark-line"),
      viewpoint: oneOf(ground.viewpoint, SECTION_VIEWPOINTS, "elevation"),
      camera: isCameraPreset(typeof ground.camera === "string" ? ground.camera : null) ? (ground.camera as CameraPresetName) : DEFAULT_CAMERA,
      style: oneOf(ground.style, STYLE_IDS, "realistic"),
      background: oneOf(ground.background, BACKGROUNDS, "paper"),
      lengthM,
      depthM,
      timelineS: typeof ground.timelineS === "number" && Number.isFinite(ground.timelineS) ? clampTimeline(ground.timelineS) : null,
      placements: Array.isArray(ground.placements)
        ? ground.placements.flatMap((item) =>
            isRecord(item) && typeof item.id === "string" && isSlug(item.asset)
              ? [{ id: item.id, asset: item.asset, xM: Math.min(Math.max(finite(item.xM, 0), 0), lengthM), zM: Math.min(Math.max(finite(item.zM, 0), -depthM / 2), depthM / 2), yawDeg: wrapYaw(finite(item.yawDeg, 0)), pick: sanitizePick(item.pick), offsetS: finite(item.offsetS, 0), mirrored: item.mirrored === true, ...(typeof item.autoTiming === "boolean" ? { autoTiming: item.autoTiming } : {}), ...(typeof item.speedMS === "number" && Number.isFinite(item.speedMS) ? { speedMS: within(item.speedMS, 0.05, 100) } : {}), ...(typeof item.holdRouteS === "number" && Number.isFinite(item.holdRouteS) && typeof item.holdS === "number" && Number.isFinite(item.holdS) ? { holdRouteS: within(item.holdRouteS, 0, 3600) } : {}), ...((item.facing === "automatic" || item.facing === "forward" || item.facing === "backward") ? { facing: item.facing } : {}), ...(Array.isArray(item.phases) ? { phases: item.phases.flatMap((phase: unknown) => isRecord(phase) && typeof phase.at === "number" && Number.isFinite(phase.at) && typeof phase.clip === "string" && isSlug(phase.clip) ? [{ at: within(phase.at, 0, 1), clip: phase.clip, ...((phase.facing === "automatic" || phase.facing === "forward" || phase.facing === "backward") ? { facing: phase.facing as "automatic" | "forward" | "backward" } : {}) }] : []).sort((a: { at: number }, b: { at: number }) => a.at - b.at) } : {}), ...(Array.isArray(item.dwells) ? { dwells: item.dwells.flatMap((dwell: unknown) => isRecord(dwell) && typeof dwell.at === "number" && Number.isFinite(dwell.at) && typeof dwell.clip === "string" && isSlug(dwell.clip) && (dwell.durationS === null || (typeof dwell.durationS === "number" && Number.isFinite(dwell.durationS) && dwell.durationS > 0)) ? [{ at: within(dwell.at, 0, 1), clip: dwell.clip, durationS: dwell.durationS === null ? null : Math.min(dwell.durationS, 3600) }] : []).sort((a: { at: number }, b: { at: number }) => a.at - b.at) } : {}), ...(Array.isArray(item.path) ? { path: item.path.flatMap((point: unknown) => isRecord(point) && typeof point.xM === "number" && Number.isFinite(point.xM) && typeof point.zM === "number" && Number.isFinite(point.zM) ? [{ xM: within(point.xM, 0, lengthM), zM: within(point.zM, -depthM / 2, depthM / 2) }] : []) } : {}), ...clampTrack({ startS: finite(item.startS, TRACK_DEFAULTS.startS), durationS: typeof item.durationS === "number" && Number.isFinite(item.durationS) ? item.durationS : null, speed: finite(item.speed, TRACK_DEFAULTS.speed), loop: item.loop !== false, holdS: typeof item.holdS === "number" && Number.isFinite(item.holdS) ? item.holdS : null }) }]
              : [],
          )
        : [],
    },
  };
}

/** 🚨️ What a stored document holds that cannot be read, in words: an unknown viewpoint is reported and replaced by the side elevation, never replaced silently. */
export function storedProblems(value: unknown): readonly Text[] {
  if (!isRecord(value) || value.version !== STORAGE_VERSION || !isRecord(value.state)) return [];
  const { preferences, playground } = value.state;
  const named = [
    { viewpoint: isRecord(preferences) ? preferences.previewViewpoint : undefined, known: PLANAR_VIEWPOINTS as readonly unknown[] },
    { viewpoint: isRecord(playground) ? playground.viewpoint : undefined, known: SECTION_VIEWPOINTS as readonly unknown[] },
  ];
  return named.flatMap(({ viewpoint, known }) => (viewpoint === undefined || known.includes(viewpoint) ? [] : [{ en: `The saved viewpoint "${String(viewpoint)}" is unknown; the side elevation is used instead.`, de: `Die gespeicherte Blickrichtung "${String(viewpoint)}" ist unbekannt; stattdessen wird die Seitenansicht verwendet.` }]));
}

/** 📦️ Whether what the store holds survives a reload. */
export type PersistenceMode = "durable" | "volatile";

/** 🔑️ Keys retired after the transactional journal initializes from the folded projection. */
export const EVENT_PREFIX = `${STORAGE_KEY}.event.`;
/** 🔑️ The former shared base projection. */
export const BASE_KEY = `${STORAGE_KEY}.base`;

/** 🏪️ A local-first store with optimistic edits and a transactional bounded journal. */
export class ArchiveStore {
  #state: ArchiveState = INITIAL_STATE;
  #base: ArchiveState = INITIAL_STATE;
  #revision = 0;
  #mode: PersistenceMode = "volatile";
  #problems: readonly Text[] = [];
  #ready = false;
  #busy = false;
  #needsRefresh = false;
  #dispatching = false;
  #retired = false;
  readonly #pending: ArchiveEvent[] = [];
  readonly #listeners = new Set<() => void>();
  readonly #observers = new Set<(event: ArchiveEvent) => void>();
  readonly #storage: StorageArea;
  readonly #journal: ArchiveJournal;
  readonly #views: readonly View[];
  readonly #durable: boolean;

  constructor(storage: StorageArea, views: readonly View[], durable = true) {
    this.#storage = storage; this.#views = views;
    this.#journal = storage.journal ?? memoryJournal(reduce);
    this.#durable = durable && storage.journal !== undefined;
    try {
      const raw = storage.getItem(STORAGE_KEY);
      let parsed: unknown = null;
      try { if (raw !== null) parsed = JSON.parse(raw); } catch { parsed = null; }
      this.#base = sanitize(parsed, views); this.#state = this.#base; this.#problems = storedProblems(parsed);
    } catch { this.#mode = "volatile"; }
    this.#refresh();
  }

  get problems(): readonly Text[] { return this.#problems; }
  get ready(): boolean { return this.#ready; }
  get mode(): PersistenceMode { return this.#mode; }
  getSnapshot = (): ArchiveState => this.#state;
  subscribe = (listener: () => void): (() => void) => { this.#listeners.add(listener); return () => void this.#listeners.delete(listener); };
  observe(observer: (event: ArchiveEvent) => void): () => void { this.#observers.add(observer); return () => void this.#observers.delete(observer); }

  dispatch(event: ArchiveEvent): void {
    const before = this.#state, mode = this.#mode;
    const next = reduce(this.#state, event);
    if (next === this.#state) { if (this.#pending.length > 0) this.#flush(); return; }
    this.#state = next; this.#pending.push(event); this.#mode = "volatile";
    this.#dispatching = true;
    for (const observer of [...this.#observers]) observer(event);
    this.#flush();
    this.#dispatching = false;
    this.#announce(before, mode);
  }

  reload(): void { this.#refresh(); }

  watch(target: Pick<Window, "addEventListener" | "removeEventListener">): () => void {
    const onStorage = (event: Event): void => { const key = (event as StorageEvent).key; if (key === null || key === STORAGE_KEY) this.reload(); };
    const retry = (): void => { this.reload(); };
    target.addEventListener("storage", onStorage); target.addEventListener("focus", retry); target.addEventListener("online", retry);
    const stop = this.#storage.listen?.(retry);
    return () => { stop?.(); target.removeEventListener("storage", onStorage); target.removeEventListener("focus", retry); target.removeEventListener("online", retry); };
  }

  #announce(before: ArchiveState, mode: PersistenceMode): void {
    if (this.#dispatching) return;
    if (this.#state === before && this.#mode !== mode) this.#state = { ...this.#state };
    if (this.#state !== before || this.#mode !== mode) for (const listener of [...this.#listeners]) listener();
  }

  #accept(head: JournalHead): void {
    if (!Number.isSafeInteger(head.revision) || head.revision < this.#revision) return;
    const base = sanitize({ version: STORAGE_VERSION, state: head.state }, this.#views);
    this.#base = base; this.#revision = head.revision;
    const next = this.#pending.reduce(reduce, base);
    if (JSON.stringify(next) !== JSON.stringify(this.#state)) this.#state = next;
    this.#mode = this.#durable && this.#ready && this.#pending.length === 0 ? "durable" : "volatile";
  }

  #refresh(): void {
    if (this.#busy) { this.#needsRefresh = true; return; }
    this.#needsRefresh = false;
    const before = this.#state, mode = this.#mode;
    try {
      const result = this.#journal.read(this.#base);
      if (result instanceof Promise) {
        result.then((head) => { if (this.#busy) { this.#needsRefresh = true; return; } const prior = this.#state, old = this.#mode; this.#ready = true; this.#accept(head); this.#retire(); this.#project(); this.#flush(); this.#announce(prior, old); }, () => { const prior = this.#state, old = this.#mode; this.#mode = "volatile"; this.#announce(prior, old); });
      } else { this.#ready = true; this.#accept(result); this.#retire(); this.#project(); this.#flush(); }
    } catch { this.#mode = "volatile"; }
    this.#announce(before, mode);
  }

  #flush(): void {
    if (!this.#ready || this.#busy || this.#pending.length === 0) return;
    this.#busy = true;
    const event = this.#pending[0]!;
    const success = (head: JournalHead): void => {
      const before = this.#state, mode = this.#mode;
      this.#pending.shift(); this.#busy = false; this.#accept(head); this.#project(); try { this.#storage.broadcast?.(); } catch {} if (this.#needsRefresh) this.#refresh(); else this.#flush(); this.#announce(before, mode);
    };
    const failure = (): void => { const before = this.#state, mode = this.#mode; this.#busy = false; this.#mode = "volatile"; if (this.#needsRefresh) this.#refresh(); this.#announce(before, mode); };
    try { const result = this.#journal.commit(this.#base, event); if (result instanceof Promise) result.then(success, failure); else success(result); }
    catch { failure(); }
  }

  #project(): void {
    if (this.#pending.length > 0 || this.#revision === 0) return;
    try { const raw = JSON.stringify({ version: STORAGE_VERSION, state: this.#base }); if (this.#storage.getItem(STORAGE_KEY) !== raw) this.#storage.setItem(STORAGE_KEY, raw); } catch {}
  }

  #retire(): void {
    if (this.#retired || !this.#durable) return;
    try {
      if (this.#storage.length === undefined || this.#storage.key === undefined) return;
      let index = this.#storage.length - 1;
      this.#retired = true;
      const step = (): void => {
        try {
          for (let remaining = 32; remaining > 0 && index >= 0; remaining--, index--) { const key = this.#storage.key!(index); if (key === BASE_KEY || key?.startsWith(EVENT_PREFIX)) this.#storage.removeItem(key); }
          if (index >= 0) setTimeout(step, 0);
        } catch { this.#retired = false; }
      };
      setTimeout(step, 0);
    } catch {}
  }
}

/** 🪝️ Subscribes a component to the folded state. */
export function useArchiveState(store: ArchiveStore): ArchiveState {
  return useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);
}
