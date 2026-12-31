/** 📡️ The live conditions of one archive: a change shows at once and is coalesced, newest wins, into one persisted `preferences-changed` event once the reader rests; the address of every page carries the persisted value, and an address that names conditions sets them.
 *
 * @see ../🟦️.ts — the value and its parameters
 * @see ../../💾️persistence/🟦️.ts — the preference
 */
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { Slug } from "@teaching/staffage";
import type { ArchiveStore } from "../../💾️persistence/🟦️.ts";
import { navigate, useAddress } from "../../🗺️routing/🟦️.ts";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { CONDITION_PARAMS, conditionsKey, dayOfDate, loadStations, namesStation, readConditions, sanitizeConditions, startingConditions, stationOf, writeConditions, type Conditions } from "../🟦️.ts";

/** ⏳️ How long the reader rests before the live value is persisted and written into the address. */
export const SETTLE_MS = 250;

/** 🏪️ The live value on top of the persisted one. */
export class LiveConditions {
  #live: { readonly value: Conditions | null } | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  readonly #listeners = new Set<() => void>();
  readonly #store: ArchiveStore;

  constructor(store: ArchiveStore) {
    this.#store = store;
    store.subscribe(() => this.#emit());
  }

  get = (): Conditions | null => (this.#live === null ? (this.#store.getSnapshot().preferences.conditions ?? null) : this.#live.value);

  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  set(value: Conditions | null): void {
    value = value === null ? null : sanitizeConditions(value);
    if (conditionsKey(value) === conditionsKey(this.get())) return;
    this.#live = { value };
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.settle(), SETTLE_MS);
    this.#emit();
  }

  settle(): void {
    clearTimeout(this.#timer);
    const live = this.#live;
    if (live === null) return;
    this.#live = null;
    this.#store.dispatch({ type: "preferences-changed", patch: { conditions: live.value } });
    this.#emit();
  }

  #emit(): void {
    for (const listener of [...this.#listeners]) listener();
  }
}

const lives = new WeakMap<ArchiveStore, LiveConditions>();

/** 🔌️ The one live value of a store. */
export function liveConditions(store: ArchiveStore): LiveConditions {
  let live = lives.get(store);
  if (live === undefined) lives.set(store, (live = new LiveConditions(store)));
  return live;
}

/** 🪝️ The conditions now and the way to change them. */
export function useConditions(): readonly [Conditions | null, (next: Conditions | null) => void] {
  const { store } = useArchive();
  const live = liveConditions(store);
  const value = useSyncExternalStore(live.subscribe, live.get, live.get);
  return [value, useCallback((next: Conditions | null) => live.set(next), [live])];
}

/** 🌬️ Whether the thermal view takes its air from the conditions, and the way to change it. */
export function useSeasonAir(): readonly [boolean, (follow: boolean) => void] {
  const { store } = useArchive();
  const follow = useSyncExternalStore(store.subscribe, () => store.getSnapshot().preferences.seasonAir === true, () => false);
  return [follow, useCallback((seasonAir: boolean) => store.dispatch({ type: "preferences-changed", patch: { seasonAir } }), [store])];
}

/** 📥️ What an explicit address shows: its own place and day; a part it leaves out or writes unreadably stays as the reader had it. */
function addressed(params: URLSearchParams, remembered: Conditions | null): Conditions | null {
  const today = dayOfDate(new Date());
  const read = readConditions((name) => params.get(name), today);
  const day = Number(params.get("day") ?? Number.NaN);
  return read ?? (Number.isFinite(day) ? sanitizeConditions({ ...(remembered ?? startingConditions(today)), day, calendar: undefined }) : null);
}

/** 🗺️ Keeps the address and the persisted conditions one value; mounted once by the app. */
export function useConditionsAddress(): void {
  const { store } = useArchive();
  const { route, params, hash } = useAddress();
  const [seasonAir] = useSeasonAir();
  const persisted = useSyncExternalStore(store.subscribe, () => conditionsKey(store.getSnapshot().preferences.conditions ?? null), () => "");
  const seen = useRef<string | null>(null);
  const [stationsReady, setStationsReady] = useState(false);
  useEffect(() => {
    const at = params.get("at");
    const explicit = params.has("at") || params.has("day");
    if (explicit && !stationsReady && (at === null || (namesStation(at) && stationOf(at as Slug) === undefined))) {
      void loadStations().then(() => setStationsReady(true), () => undefined);
      return;
    }
    const arrived = seen.current !== hash;
    seen.current = hash;
    const named = arrived && explicit ? addressed(params, store.getSnapshot().preferences.conditions ?? null) : null;
    if (named !== null && conditionsKey(named) !== persisted) {
      const live = liveConditions(store);
      live.set(named);
      live.settle();
      if (params.get("wx") === "1" && !seasonAir) store.dispatch({ type: "preferences-changed", patch: { seasonAir: true } });
      return;
    }
    const next = new URLSearchParams(params);
    for (const name of [...CONDITION_PARAMS, "wx"]) next.delete(name);
    const conditions = store.getSnapshot().preferences.conditions ?? null;
    writeConditions(conditions, (name, value) => next.set(name, value));
    if (conditions !== null && seasonAir) next.set("wx", "1");
    if (next.toString() !== params.toString()) {
      seen.current = null;
      navigate(route, next, true);
    }
  }, [hash, persisted, seasonAir, stationsReady]);
}
