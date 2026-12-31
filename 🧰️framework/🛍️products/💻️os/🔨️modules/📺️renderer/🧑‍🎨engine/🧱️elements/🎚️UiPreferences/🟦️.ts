/** 🎚️ Canonical host adapter for persisted local OS UI preferences. */

import { OsShellConfig } from "../../../../../../../🔨️modules/🖥️platform/🟦️.ts";
import type { StoragePort } from "@semio-tech/framework";
import { useEffect, useState } from "../⚛️react-port/🟦️.ts";
import { parseUiDriver } from "@semio-tech/ui/elements/UiDriver";
import { parseUiTheme } from "@semio-tech/ui-styling/theme";
import type { ElementsSurfaceAppearance, UiChromeLayout, UiDriver, UiLocale, UiTheme } from "@semio-tech/ui-react";
import { applyUiPreferencesConfigMutation, type UiPreferencesConfigMutation } from "@semio-tech/framework/config/mutations";
import { parseUiPreferences, type UiDriver as CanonicalUiDriver, type UiPreferenceDataClass, type UiPreferenceKey, type UiPreferences, type UiTheme as CanonicalUiTheme, type UserNamedLayout } from "@semio-tech/framework/config/schema";
import { USER_PREFERENCE_MUTATION_MAX_BYTES } from "@semio-tech/framework/directory/schema";

export const UI_PREFERENCES_CONFIG_SCHEMA = "os.config.ui-preferences";

/** 🗂️ Which preference key each mutation writes and which data class that key follows: the shared-lane authority the composition root supplies, because it is read from schema documents a product owns. */
export type UiPreferenceVocabularyV1 = Readonly<{
  knows(mutationName: string): boolean;
  keyOf(mutation: UiPreferencesConfigMutation): UiPreferenceKey;
  dataClassOf(mutation: UiPreferencesConfigMutation): UiPreferenceDataClass;
}>;

/** 🏠️ The vocabulary of a host that was given none: no mutation is known, so every preference stays on this device and no shared change is accepted from a lane. */
export const LOCAL_ONLY_UI_PREFERENCE_VOCABULARY_V1: UiPreferenceVocabularyV1 = Object.freeze({
  knows: () => false,
  keyOf: () => {
    throw new Error("ui-preference-vocabulary-absent");
  },
  dataClassOf: () => "persistedLocalOnly",
});

export interface UiPreferencesEventLog {
  readonly version: 1;
  readonly events: readonly UiPreferencesConfigMutation[];
}

type UiPreferencesSubscriber = {
  readonly storage: StoragePort;
  readonly listener: (preferences: UiPreferences) => void;
  raw: string | undefined;
};

const subscribers = new Set<UiPreferencesSubscriber>();
let browserStorageListenerInstalled = false;

export interface ResolvedUiPreferences {
  readonly appearance: ElementsSurfaceAppearance;
  readonly layout: UiChromeLayout;
  readonly driverId: string;
  readonly customDrivers: Record<string, UiDriver>;
  readonly locale: UiLocale;
  readonly terminology: string;
  readonly themeId: string;
  readonly customThemes: Record<string, UiTheme>;
  readonly keybindingOverrides: Record<string, string>;
  readonly namedLayouts: Readonly<Record<string, Readonly<Record<string, UserNamedLayout>>>>;
}

export const emptyUiPreferences = (): UiPreferences => ({
  appearance: null,
  layout: null,
  driverId: null,
  customDrivers: {},
  locale: null,
  terminology: null,
  operationRevealDelay: null,
  themeId: null,
  customThemes: {},
  keybindingOverrides: {},
  namedLayouts: {},
});

function rawUiPreferencesEventLog(storage: StoragePort): string | undefined {
  return new OsShellConfig(storage).getPreference(UI_PREFERENCES_CONFIG_SCHEMA);
}

function parseUiPreferencesEventLog(raw: string | undefined): UiPreferencesEventLog {
  if (raw === undefined) return { version: 1, events: [] };
  try {
    const value = JSON.parse(raw) as { readonly version?: unknown; readonly events?: unknown };
    if (value.version !== 1 || !Array.isArray(value.events)) return { version: 1, events: [] };
    let projection = emptyUiPreferences();
    for (const event of value.events) {
      projection = parseUiPreferences(applyUiPreferencesConfigMutation(projection, event as UiPreferencesConfigMutation));
    }
    return { version: 1, events: value.events as UiPreferencesConfigMutation[] };
  } catch {
    return { version: 1, events: [] };
  }
}

export function readUiPreferenceEvents(storage: StoragePort): readonly UiPreferencesConfigMutation[] {
  return parseUiPreferencesEventLog(rawUiPreferencesEventLog(storage)).events;
}

export function replayUiPreferenceEvents(events: readonly UiPreferencesConfigMutation[]): UiPreferences {
  return events.reduce((projection, event) => parseUiPreferences(applyUiPreferencesConfigMutation(projection, event)), emptyUiPreferences());
}

export function readUiPreferences(storage: StoragePort): UiPreferences {
  return replayUiPreferenceEvents(readUiPreferenceEvents(storage));
}

function publishUiPreferences(): void {
  for (const subscriber of subscribers) {
    const raw = rawUiPreferencesEventLog(subscriber.storage);
    if (raw === subscriber.raw) continue;
    subscriber.raw = raw;
    subscriber.listener(readUiPreferences(subscriber.storage));
  }
}

function installBrowserStorageListener(): void {
  if (browserStorageListenerInstalled || typeof window === "undefined") return;
  browserStorageListenerInstalled = true;
  window.addEventListener("storage", publishUiPreferences);
}

export function subscribeUiPreferences(storage: StoragePort, listener: (preferences: UiPreferences) => void): () => void {
  installBrowserStorageListener();
  const subscriber: UiPreferencesSubscriber = { storage, listener, raw: rawUiPreferencesEventLog(storage) };
  subscribers.add(subscriber);
  return () => subscribers.delete(subscriber);
}

export function commitUiPreferencesConfigMutation(storage: StoragePort, mutation: UiPreferencesConfigMutation): UiPreferences {
  return appendUiPreferencesConfigMutations(storage, [mutation]);
}

function appendUiPreferencesConfigMutations(storage: StoragePort, mutations: readonly UiPreferencesConfigMutation[]): UiPreferences {
  const events = [...readUiPreferenceEvents(storage), ...mutations];
  const next = replayUiPreferenceEvents(events);
  if (mutations.length === 0) return next;
  new OsShellConfig(storage).setPreference(UI_PREFERENCES_CONFIG_SCHEMA, JSON.stringify({ version: 1, events } satisfies UiPreferencesEventLog));
  publishUiPreferences();
  return next;
}

//#region 🌐️PreferenceLane
/** 🌐️ The preference vocabulary id a `user.preference-recorded` event carries for these preferences. */
export const UI_PREFERENCES_LANE_SCHEMA_V1 = "os.config.ui-preferences.v1";
/** 🌐️ Where a device keeps each lane's frontier and not yet acknowledged changes (`semio.os.config` preferences). */
export const UI_PREFERENCES_LANE_CONFIG_SCHEMA = "os.config.ui-preferences-lane";

/** 🌐️ One change of a `persistedShared` preference waiting for the hub: `id` travels inside the recorded envelope so the
 * device recognizes its own change when the lane hands it back; `requestId` makes every resend the same directory
 * command (`previously-accepted`). */
export type UiPreferenceLaneEntryV1 = { readonly id: string; readonly requestId: string; readonly mutation: UiPreferencesConfigMutation };

/** 🌐️ One device's view of one lane (one hub origin × one user): the hub seq it has folded through and its own
 * unacknowledged changes. */
export type UiPreferenceLaneStateV1 = { readonly lane: string; readonly afterSeq: number; readonly outbox: readonly UiPreferenceLaneEntryV1[] };

type UiPreferenceLaneLogV1 = { readonly version: 1; readonly lanes: Readonly<Record<string, { readonly afterSeq: number; readonly outbox: readonly UiPreferenceLaneEntryV1[] }>> };

/** 🌐️ The lane key of a signed-in user: one hub origin, one user id. */
export function uiPreferenceLaneKeyV1(hubBaseUrl: string, userId: string): string {
  return `${new URL(hubBaseUrl).origin}#${userId}`;
}

/** 🌐️ The canonical JSON text a change is recorded as — `{ id, mutation }` in that order. */
export function uiPreferenceEnvelopeTextV1(entry: Pick<UiPreferenceLaneEntryV1, "id" | "mutation">): string {
  return JSON.stringify({ id: entry.id, mutation: entry.mutation });
}

/** 🌐️ A recorded envelope back as `{ id, mutation }`, or `null` when it is not one of these preferences' shared changes: a
 * foreign vocabulary, a malformed id, a device-local key (never shared) or a mutation the schema refuses. */
export function parseUiPreferenceEnvelopeV1(vocabulary: UiPreferenceVocabularyV1, schema: string, text: string): Pick<UiPreferenceLaneEntryV1, "id" | "mutation"> | null {
  if (schema !== UI_PREFERENCES_LANE_SCHEMA_V1) return null;
  try {
    const value = JSON.parse(text) as { readonly id?: unknown; readonly mutation?: unknown };
    if (value === null || typeof value !== "object" || Array.isArray(value) || Object.keys(value).join() !== "id,mutation") return null;
    if (typeof value.id !== "string" || !/^[0-9a-f]{32}$/u.test(value.id)) return null;
    const mutation = value.mutation as UiPreferencesConfigMutation;
    if (mutation === null || typeof mutation !== "object" || !vocabulary.knows(mutation.mutation) || vocabulary.dataClassOf(mutation) !== "persistedShared") return null;
    parseUiPreferences(applyUiPreferencesConfigMutation(emptyUiPreferences(), mutation));
    return { id: value.id, mutation };
  } catch {
    return null;
  }
}

/** 🎯️ The slot a mutation writes — a key, or a key plus the entry it sets inside a map — so a newer pending change of the
 * same slot supersedes an older one that never reached the hub, and the outbox stays bounded by the slots in use. */
function uiPreferenceSlotV1(vocabulary: UiPreferenceVocabularyV1, mutation: UiPreferencesConfigMutation): string {
  const key = vocabulary.keyOf(mutation);
  if (mutation.mutation === "setKeybindingOverride") return `${key}:${mutation.controlId}`;
  if (mutation.mutation === "setCustomTheme") return `${key}:${mutation.themeId}`;
  if (mutation.mutation === "setCustomDriver") return `${key}:${mutation.driverId}`;
  if (mutation.mutation === "setNamedLayout") return `${key}:${JSON.stringify([mutation.appId, mutation.layoutId])}`;
  return key;
}

/** ➕️ Queues one change of a shared preference on a lane (a device-local one never is). */
export function queueUiPreferenceLaneV1(vocabulary: UiPreferenceVocabularyV1, state: UiPreferenceLaneStateV1, entry: UiPreferenceLaneEntryV1): UiPreferenceLaneStateV1 {
  if (vocabulary.dataClassOf(entry.mutation) !== "persistedShared") return state;
  const slot = uiPreferenceSlotV1(vocabulary, entry.mutation);
  return { ...state, outbox: [...state.outbox.filter((pending) => uiPreferenceSlotV1(vocabulary, pending.mutation) !== slot), entry] };
}

/** 🔁️ Folds a lane page into a device, in hub order, so the local projection always equals "the hub's order, then what
 * this device has not yet had accepted". The device's own changes at the head of the page are only acknowledged — they
 * already stand on top of the local log; from the first change of another device on, every change is appended in hub
 * order (the device's own included, so a later own change still wins over an earlier foreign one), and then the
 * device's still-unacknowledged changes are appended again, so an offline edit stays on top until the hub orders it.
 * Every device therefore converges on the hub's last write per slot. */
export function foldUiPreferenceLaneEventsV1(vocabulary: UiPreferenceVocabularyV1, state: UiPreferenceLaneStateV1, events: readonly { readonly seq: number; readonly schema: string; readonly mutation: string }[], throughSeqInclusive: number): { readonly state: UiPreferenceLaneStateV1; readonly append: readonly UiPreferencesConfigMutation[] } {
  let outbox = state.outbox;
  let afterSeq = state.afterSeq;
  let foreign = false;
  const ordered: UiPreferencesConfigMutation[] = [];
  for (const event of [...events].sort((left, right) => left.seq - right.seq)) {
    if (event.seq <= afterSeq) continue;
    afterSeq = event.seq;
    const envelope = parseUiPreferenceEnvelopeV1(vocabulary, event.schema, event.mutation);
    if (envelope === null) continue;
    const own = outbox.some((pending) => pending.id === envelope.id);
    if (own) outbox = outbox.filter((pending) => pending.id !== envelope.id);
    else foreign = true;
    if (foreign) ordered.push(envelope.mutation);
  }
  afterSeq = Math.max(afterSeq, throughSeqInclusive);
  return { state: { ...state, afterSeq, outbox }, append: foreign ? [...ordered, ...outbox.map((pending) => pending.mutation)] : [] };
}

function readUiPreferenceLaneLog(storage: StoragePort): UiPreferenceLaneLogV1 {
  try {
    const value = JSON.parse(new OsShellConfig(storage).getPreference(UI_PREFERENCES_LANE_CONFIG_SCHEMA) ?? "null") as UiPreferenceLaneLogV1 | null;
    return value !== null && value.version === 1 && typeof value.lanes === "object" && value.lanes !== null ? value : { version: 1, lanes: {} };
  } catch {
    return { version: 1, lanes: {} };
  }
}

/** 📖️ A device's state of one lane (a lane it never joined starts at seq 0 with nothing pending). */
export function readUiPreferenceLane(storage: StoragePort, lane: string): UiPreferenceLaneStateV1 {
  const entry = readUiPreferenceLaneLog(storage).lanes[lane];
  return { lane, afterSeq: entry?.afterSeq ?? 0, outbox: entry?.outbox ?? [] };
}

function writeUiPreferenceLane(storage: StoragePort, state: UiPreferenceLaneStateV1): void {
  const log = readUiPreferenceLaneLog(storage);
  new OsShellConfig(storage).setPreference(UI_PREFERENCES_LANE_CONFIG_SCHEMA, JSON.stringify({ version: 1, lanes: { ...log.lanes, [state.lane]: { afterSeq: state.afterSeq, outbox: state.outbox } } } satisfies UiPreferenceLaneLogV1));
}

/** 🌐️ What the shell says when a shared change is larger than one hub preference record
 * (`USER_PREFERENCE_MUTATION_MAX_BYTES`, e.g. a very large saved layout): it is kept on this device only. */
export const UI_PREFERENCE_UNSHARED_TEXT_V1 = {
  en: "This change is too large to reach your other devices — it is kept on this device only.",
  de: "Diese Änderung ist zu groß für deine anderen Geräte — sie bleibt nur auf diesem Gerät.",
} as const;

/** 📏️ Whether a shared change fits one hub preference record once enveloped (`{ id, mutation }`). */
export function uiPreferenceFitsLaneV1(mutation: UiPreferencesConfigMutation): boolean {
  return new TextEncoder().encode(uiPreferenceEnvelopeTextV1({ id: "0".repeat(32), mutation })).length <= USER_PREFERENCE_MUTATION_MAX_BYTES;
}

/** ✍️ One user change, local-first: applied to this device's log at once and, for a shared preference on a signed-in
 * lane, queued for the hub. Returns the queued entry the caller sends (`null` for a device-local change or no lane);
 * `unshared` says a shared change was too large for one hub record and stays on this device
 * ({@link uiPreferenceFitsLaneV1}). */
export function commitUiPreferenceOnLaneV1(vocabulary: UiPreferenceVocabularyV1, storage: StoragePort, mutation: UiPreferencesConfigMutation, lane: string | null, mintId: () => string): { readonly preferences: UiPreferences; readonly queued: UiPreferenceLaneEntryV1 | null; readonly unshared: boolean } {
  const preferences = commitUiPreferencesConfigMutation(storage, mutation);
  if (lane === null || vocabulary.dataClassOf(mutation) !== "persistedShared") return { preferences, queued: null, unshared: false };
  if (!uiPreferenceFitsLaneV1(mutation)) return { preferences, queued: null, unshared: true };
  const queued: UiPreferenceLaneEntryV1 = { id: mintId(), requestId: mintId(), mutation };
  writeUiPreferenceLane(storage, queueUiPreferenceLaneV1(vocabulary, readUiPreferenceLane(storage, lane), queued));
  return { preferences, queued, unshared: false };
}

/** 📥️ Folds one lane page into this device's log and lane state ({@link foldUiPreferenceLaneEventsV1}). */
export function foldUiPreferenceLanePageV1(vocabulary: UiPreferenceVocabularyV1, storage: StoragePort, lane: string, page: { readonly throughSeqInclusive: number; readonly events: readonly { readonly seq: number; readonly schema: string; readonly mutation: string }[] }): UiPreferences {
  const folded = foldUiPreferenceLaneEventsV1(vocabulary, readUiPreferenceLane(storage, lane), page.events, page.throughSeqInclusive);
  writeUiPreferenceLane(storage, folded.state);
  return appendUiPreferencesConfigMutations(storage, folded.append);
}
//#endregion 🌐️PreferenceLane

export function canonicalUiDriver(driver: UiDriver): CanonicalUiDriver {
  const { id, label, ...config } = driver;
  return { driverId: id, label, config };
}

export function canonicalUiTheme(theme: UiTheme): CanonicalUiTheme {
  const { id, label, ...config } = theme;
  return { themeId: id, label, config };
}

function resolveCustomDrivers(drivers: UiPreferences["customDrivers"]): Record<string, UiDriver> {
  const resolved: Record<string, UiDriver> = {};
  for (const [id, driver] of Object.entries(drivers)) {
    try {
      resolved[id] = parseUiDriver({ id: driver.driverId, label: driver.label, ...(driver.config as object) });
    } catch {
      continue;
    }
  }
  return resolved;
}

function resolveCustomThemes(themes: UiPreferences["customThemes"]): Record<string, UiTheme> {
  const resolved: Record<string, UiTheme> = {};
  for (const [id, theme] of Object.entries(themes)) {
    try {
      resolved[id] = parseUiTheme({ id: theme.themeId, label: theme.label, ...(theme.config as object) });
    } catch {
      continue;
    }
  }
  return resolved;
}

export function resolveUiPreferences(
  preferences: UiPreferences,
  fallback: Pick<ResolvedUiPreferences, "appearance" | "layout" | "driverId" | "locale" | "terminology" | "themeId">,
): ResolvedUiPreferences {
  return {
    appearance: preferences.appearance ?? fallback.appearance,
    layout: preferences.layout ?? fallback.layout,
    driverId: preferences.driverId ?? fallback.driverId,
    customDrivers: resolveCustomDrivers(preferences.customDrivers),
    locale: preferences.locale ?? fallback.locale,
    terminology: preferences.terminology ?? fallback.terminology,
    themeId: preferences.themeId ?? fallback.themeId,
    customThemes: resolveCustomThemes(preferences.customThemes),
    keybindingOverrides: { ...preferences.keybindingOverrides },
    namedLayouts: preferences.namedLayouts,
  };
}

//#region ⏳️OperationRevealDelay
/** ⏳️ The bounds of the operation reveal delay preference, in milliseconds, as the product's UI-preferences schema declares them (`operationRevealDelay`: `default`, `minimum`, `maximum`, `multipleOf`) — injected by the composition root, so the shell holds no second copy of the default. */
export type OperationRevealDelayBoundsV1 = Readonly<{ default: number; minimum: number; maximum: number; step: number }>;

/** ⏳️ The delay the shell applies: the stored preference or, when none is stored, the schema default, snapped to the declared step and held inside the declared range (a value stored by another version never leaves it). Reduced motion does not enter: the delay prevents flicker, not motion. */
export function resolveOperationRevealDelayV1(bounds: OperationRevealDelayBoundsV1, stored: number | null): number {
  if (stored === null) return bounds.default;
  const snapped = Math.round(stored / bounds.step) * bounds.step;
  return Math.min(bounds.maximum, Math.max(bounds.minimum, snapped));
}

/** ⚛️ The live operation reveal delay of `storage`: follows every change of the persisted preference; `0` while the host supplied no bounds, so an unconfigured host reveals every operation at once. */
export function useOperationRevealDelayV1(storage: StoragePort, bounds: OperationRevealDelayBoundsV1 | undefined): number {
  const read = (): number => (bounds === undefined ? 0 : resolveOperationRevealDelayV1(bounds, readUiPreferences(storage).operationRevealDelay));
  const [delay, setDelay] = useState(read);
  useEffect(() => {
    const sync = (preferences: UiPreferences): void => setDelay(bounds === undefined ? 0 : resolveOperationRevealDelayV1(bounds, preferences.operationRevealDelay));
    sync(readUiPreferences(storage));
    return subscribeUiPreferences(storage, sync);
  }, [storage, bounds]);
  return delay;
}
//#endregion ⏳️OperationRevealDelay
