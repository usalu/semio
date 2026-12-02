/** 💾️ The event log store: local-first, persisted local-only, append-only, replayable, shareable as a URL hash.
 *
 * The log is the truth: `dispatch` decides a command against the projected state and appends its events through a {@link LogStorage} (one line of JSON per event). Undo is not an event: it replays the log without the last rally (`undo` rewrites the stored log shorter). The storage is an interface, so the site plugs `localStorage` ({@link localLogStorage}) and the tests plug memory ({@link memoryLogStorage}); a failing storage never blocks the in-memory session.
 * A URL hash carries the commands that rebuild the log (`commandsOf`), base64url of JSON: the replay is deterministic, so the same hash gives the same match on every machine.
 *
 * @see ../📜️decide/🟦️.ts — `decide`
 * @see ../🧭️match/🟦️.ts — `project`, `commandsOf` */
import type { Command, MatchEvent } from "../../../🧬️schema/🎬️match/🟦️.ts";
import { apply } from "../📜️decide/🟦️.ts";
import { INITIAL_STATE, commandsOf, project, type MatchState } from "../🧭️match/🟦️.ts";

/** 💽️ Where the log lives: lines of JSON under a key. */
export interface LogStorage {
  read(key: string): readonly string[];
  append(key: string, lines: readonly string[]): void;
  replace(key: string, lines: readonly string[]): void;
  clear(key: string): void;
}

/** 🧠️ An in-memory storage (tests, private mode). */
export const memoryLogStorage = (): LogStorage => {
  const logs = new Map<string, string[]>();
  return {
    read: (key) => logs.get(key) ?? [],
    append: (key, lines) => void logs.set(key, [...(logs.get(key) ?? []), ...lines]),
    replace: (key, lines) => void logs.set(key, [...lines]),
    clear: (key) => void logs.delete(key),
  };
};

/** 🗄️ The part of the Web Storage API the adapter needs. */
export interface KeyValueStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** 🗄️ A storage on `localStorage` (or any Web Storage): one item per log, lines joined by a newline; every access is guarded, a blocked storage reads as empty and drops writes. */
export const localLogStorage = (storage: KeyValueStorage): LogStorage => {
  const read = (key: string): string[] => {
    try {
      const raw = storage.getItem(key);
      return raw ? raw.split("\n").filter((l) => l.length > 0) : [];
    } catch {
      return [];
    }
  };
  const write = (key: string, lines: readonly string[]): void => {
    try {
      storage.setItem(key, lines.join("\n"));
    } catch {
      /* the session continues in memory */
    }
  };
  return {
    read,
    append: (key, lines) => write(key, [...read(key), ...lines]),
    replace: write,
    clear: (key) => {
      try {
        storage.removeItem(key);
      } catch {
        /* nothing to clear */
      }
    },
  };
};

const b64 = (s: string): string => {
  let bin = "";
  for (const b of new TextEncoder().encode(s)) bin += String.fromCharCode(b);
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
};
const unb64 = (s: string): string => {
  const bin = atob(s.replace(/-/g, "+").replace(/_/g, "/"));
  return new TextDecoder().decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)));
};

/** 🔗️ The hash fragment (`m=...`) that rebuilds a log. */
export const encodeHash = (events: readonly MatchEvent[]): string => `m=${b64(JSON.stringify(commandsOf(events)))}`;

/** 🔗️ The commands of a hash fragment; an empty list for anything that is not one. */
export const decodeHash = (hash: string): Command[] => {
  const m = /(?:^|[#&])m=([A-Za-z0-9_-]+)/.exec(hash);
  if (!m) return [];
  try {
    const v = JSON.parse(unb64(m[1]!)) as unknown;
    return Array.isArray(v) ? (v as Command[]) : [];
  } catch {
    return [];
  }
};

/** 🧰️ The store of one match. */
export interface MatchStore {
  state(): MatchState;
  events(): readonly MatchEvent[];
  dispatch(command: Command): readonly MatchEvent[];
  undo(): boolean;
  reset(): void;
  replay(upToSeq?: number): MatchState;
  hash(): string;
  load(hash: string): void;
  subscribe(listener: (state: MatchState, events: readonly MatchEvent[]) => void): () => void;
}

/** 🧰️ Creates a store over `storage` under `key`, replaying whatever the storage holds. `clock` stamps `at` on commands that carry none (default 0, deterministic). */
export const createMatchStore = (storage: LogStorage, key = "volleyball.match", clock: () => number = () => 0): MatchStore => {
  let events: MatchEvent[] = [];
  let state = INITIAL_STATE;
  const listeners = new Set<(s: MatchState, e: readonly MatchEvent[]) => void>();
  const notify = (): void => listeners.forEach((l) => l(state, events));
  const adopt = (list: MatchEvent[]): void => {
    events = list;
    state = project(list);
  };
  try {
    adopt(storage.read(key).map((l) => JSON.parse(l) as MatchEvent));
  } catch {
    adopt([]);
  }
  const store: MatchStore = {
    state: () => state,
    events: () => events,
    dispatch(command) {
      const stamped = command.at === undefined ? ({ ...command, at: clock() } as Command) : command;
      const result = apply(state, stamped);
      storage.append(key, result.events.map((e) => JSON.stringify(e)));
      events = [...events, ...result.events];
      state = result.state;
      notify();
      return result.events;
    },
    undo() {
      let cut = -1;
      for (let i = events.length - 1; i >= 0; i--) if (events[i]!.type === "RallyStarted") { cut = i; break; }
      if (cut < 0) cut = events.findIndex((e) => e.type === "MatchStarted");
      if (cut < 0) return false;
      adopt(events.slice(0, cut));
      storage.replace(key, events.map((e) => JSON.stringify(e)));
      notify();
      return true;
    },
    reset() {
      storage.clear(key);
      adopt([]);
      notify();
    },
    replay: (upToSeq) => project(upToSeq === undefined ? events : events.filter((e) => e.seq <= upToSeq)),
    hash: () => encodeHash(events),
    load(hash) {
      const commands = decodeHash(hash);
      storage.clear(key);
      adopt([]);
      for (const c of commands) store.dispatch(c);
      notify();
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
  return store;
};
