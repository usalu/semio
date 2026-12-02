/** 💾️ The store is event sourced: the state is the fold of its events, a decision is an event, undo is the log without its last decision, every event is written through to storage, a damaged or foreign document is dropped, blocked storage falls back to memory and another tab's write arrives as a `storage` event.
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts */
import { describe, expect, it } from "vitest";
import type { RallyChoices } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🟦️.ts";
import { INITIAL_STATE, STORAGE_KEY, STORAGE_VERSION, SiteStore, memoryStorage, reduce, sanitizePreferences, sanitizeState, type SiteEvent, type StorageArea } from "../../🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts";

const SETUP = { discipline: "indoor", net: "men", role: "OH1", rotation: 3, serving: false, bestOf: 1 } as const;
const DECISIONS: readonly RallyChoices[] = [{ winner: "us", attackOutcome: "kill" }, { winner: "them", serveTechnique: "serve-jump-float", attackOutcome: "kill" }, { winner: "us", setChoice: "pipe", attackOutcome: "kill" }];
const started = (): SiteEvent => ({ type: "session-started", session: { setup: SETUP, commands: [] } });
const fold = (events: readonly SiteEvent[]) => events.reduce(reduce, INITIAL_STATE);

describe("the fold", () => {
  it("starts empty with no language", () => {
    expect(INITIAL_STATE.preferences.language).toBeUndefined();
    expect(INITIAL_STATE.session).toBeNull();
  });
  it("appends decisions in order", () => {
    const state = fold([started(), ...DECISIONS.map((command): SiteEvent => ({ type: "decided", command }))]);
    expect(state.session?.commands).toEqual(DECISIONS);
    expect(state.session?.setup).toEqual(SETUP);
  });
  it("undoes by dropping the last decision, which equals replaying the log without it", () => {
    const decided = DECISIONS.map((command): SiteEvent => ({ type: "decided", command }));
    for (let count = 1; count <= decided.length; count++) {
      const undone = fold([started(), ...decided.slice(0, count), { type: "undone" }]);
      const replayed = fold([started(), ...decided.slice(0, count - 1)]);
      expect(undone).toEqual(replayed);
    }
    expect(fold([started(), { type: "undone" }]).session?.commands).toEqual([]);
  });
  it("ignores decisions and undo without a session", () => {
    expect(reduce(INITIAL_STATE, { type: "decided", command: DECISIONS[0]! })).toBe(INITIAL_STATE);
    expect(reduce(INITIAL_STATE, { type: "undone" })).toBe(INITIAL_STATE);
  });
  it("ends the session but keeps the preferences", () => {
    const state = fold([{ type: "preferences-changed", patch: { language: "de", units: "ft" } }, started(), { type: "session-ended" }]);
    expect(state.session).toBeNull();
    expect(state.preferences).toMatchObject({ language: "de", units: "ft" });
    expect(fold([{ type: "preferences-changed", patch: { language: "de" } }, { type: "everything-cleared" }])).toEqual(INITIAL_STATE);
  });
});

describe("sanitizing", () => {
  it("falls back to defaults for every unknown preference", () => {
    expect(sanitizePreferences({ language: "fr", theme: "neon", motion: 3, contrast: "x", textSize: "huge", units: "yd", hand: "both", layout: "cube", view: "up", speed: 2, overlap: "yes" })).toEqual(INITIAL_STATE.preferences);
    expect(sanitizePreferences({ language: "de", speed: 0.25, view: "top", units: "ft" })).toMatchObject({ language: "de", speed: 0.25, view: "top", units: "ft" });
  });
  it("drops a session without decisions list and keeps only valid decisions", () => {
    expect(sanitizeState({ session: { setup: SETUP } }).session).toBeNull();
    expect(sanitizeState({ session: { setup: SETUP, commands: [{ winner: "us", attackOutcome: "kill" }, { winner: "us" }, { winner: "nobody", attackOutcome: "kill" }, 7, null] } }).session?.commands).toEqual([{ winner: "us", attackOutcome: "kill" }]);
    expect(sanitizeState("garbage")).toEqual(INITIAL_STATE);
  });
});

describe("the store", () => {
  it("writes every event through as a versioned snapshot and reads it back", () => {
    const storage = memoryStorage();
    const store = new SiteStore(storage, true);
    store.dispatch({ type: "preferences-changed", patch: { language: "en" } });
    store.dispatch(started());
    store.dispatch({ type: "decided", command: DECISIONS[0]! });
    const stored = JSON.parse(storage.getItem(STORAGE_KEY)!) as { version: number; state: unknown };
    expect(stored.version).toBe(STORAGE_VERSION);
    expect(new SiteStore(storage, true).getSnapshot()).toEqual(store.getSnapshot());
    expect(store.events.map((event) => event.type)).toEqual(["preferences-changed", "session-started", "decided"]);
  });
  it("drops a document of another version instead of migrating it", () => {
    const storage = memoryStorage();
    storage.setItem(STORAGE_KEY, JSON.stringify({ version: STORAGE_VERSION + 1, state: { preferences: { language: "de" } } }));
    expect(new SiteStore(storage, true).getSnapshot()).toEqual(INITIAL_STATE);
    storage.setItem(STORAGE_KEY, "{broken");
    expect(new SiteStore(storage, true).getSnapshot()).toEqual(INITIAL_STATE);
  });
  it("keeps working in memory when storage refuses to write", () => {
    const blocked: StorageArea = { getItem: () => null, setItem: () => { throw new Error("quota"); }, removeItem: () => undefined };
    const store = new SiteStore(blocked, true);
    store.dispatch({ type: "preferences-changed", patch: { language: "de" } });
    expect(store.mode).toBe("volatile");
    expect(store.getSnapshot().preferences.language).toBe("de");
  });
  it("tells subscribers and adopts another tab's write", () => {
    const storage = memoryStorage();
    const store = new SiteStore(storage, true);
    let heard = 0;
    store.subscribe(() => void (heard += 1));
    const listeners = new Set<EventListener>();
    const stop = store.watch({ addEventListener: (_type: string, listener: EventListenerOrEventListenerObject) => void listeners.add(listener as EventListener), removeEventListener: (_type: string, listener: EventListenerOrEventListenerObject) => void listeners.delete(listener as EventListener) } as Pick<Window, "addEventListener" | "removeEventListener">);
    store.dispatch({ type: "preferences-changed", patch: { theme: "dark" } });
    const other = new SiteStore(storage, true);
    other.dispatch({ type: "preferences-changed", patch: { theme: "light", language: "de" } });
    for (const listener of listeners) listener({ key: STORAGE_KEY } as unknown as Event);
    expect(store.getSnapshot().preferences).toMatchObject({ theme: "light", language: "de" });
    expect(heard).toBe(2);
    stop();
    expect(listeners.size).toBe(0);
  });
});
