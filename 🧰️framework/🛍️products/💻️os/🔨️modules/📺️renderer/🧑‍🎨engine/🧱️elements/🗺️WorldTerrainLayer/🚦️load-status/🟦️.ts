/** 🚦️ What the terrain layer is doing or why it failed, the store that carries it out of the 3D canvas, and its English and German wording. Schema: {@link ./🧬️schema/🔣️.json}. */

export type TerrainLoadFailure = "data" | "engine" | "grid" | "source";

export type TerrainTileCounts = {
  readonly kind: "tiles";
  readonly total: number;
  readonly loaded: number;
  readonly failed: number;
  readonly retrying: number;
  readonly stopped: boolean;
  readonly pick: boolean;
  readonly strokeLimited?: boolean;
};

export type TerrainLoadStatus = { readonly kind: "engine" } | { readonly kind: "failed"; readonly failure: TerrainLoadFailure } | TerrainTileCounts;

export type TerrainLoadNotice = { readonly progress: string; readonly alert: string; readonly retry: boolean; readonly cancel: boolean };

export type TerrainLoadControls = { readonly retry: () => void; readonly cancel: () => void };

type Language = "en" | "de";

const NUMBERS: Readonly<Record<Language, Intl.NumberFormat>> = { en: new Intl.NumberFormat("en-US"), de: new Intl.NumberFormat("de-DE") };

const TEXTS = {
  en: {
    engine: "Loading terrain view…",
    data: "The terrain description could not be read. Reopen the terrain.",
    engineFailed: "The terrain view could not be started. Try again.",
    grid: "The elevation grid was rejected. Check its size and values.",
    source: "No elevation source is configured. Create or import an elevation grid.",
    pick: "The point under the pointer could not be read. Move the pointer and try again.",
    loading: (loaded: string, total: string) => `Loading terrain: ${loaded} of ${total} tiles.`,
    retrying: (count: number, text: string) => `Retrying ${text} ${count === 1 ? "tile" : "tiles"}.`,
    failed: (_count: number, text: string, total: string) => `${text} of ${total} terrain tiles could not be loaded. Retry to load them.`,
    stopped: (loaded: string, total: string) => `Terrain loading stopped: ${loaded} of ${total} tiles.`,
    strokeLimit: "The brush stroke is too large. Use a smaller radius or a shorter stroke.",
    retry: "Retry",
    cancel: "Stop loading",
  },
  de: {
    engine: "Geländeansicht wird geladen…",
    data: "Die Geländebeschreibung konnte nicht gelesen werden. Das Gelände erneut öffnen.",
    engineFailed: "Die Geländeansicht konnte nicht gestartet werden. Erneut versuchen.",
    grid: "Das Höhenraster wurde abgelehnt. Größe und Werte prüfen.",
    source: "Keine Höhenquelle ist konfiguriert. Ein Höhenraster erstellen oder importieren.",
    pick: "Der Punkt unter dem Zeiger konnte nicht gelesen werden. Den Zeiger bewegen und erneut versuchen.",
    loading: (loaded: string, total: string) => `Gelände wird geladen: ${loaded} von ${total} Kacheln.`,
    retrying: (count: number, text: string) => (count === 1 ? `${text} Kachel wird erneut geladen.` : `${text} Kacheln werden erneut geladen.`),
    failed: (count: number, text: string, total: string) => `${text} von ${total} Geländekacheln ${count === 1 ? "konnte" : "konnten"} nicht geladen werden. Zum Nachladen erneut versuchen.`,
    stopped: (loaded: string, total: string) => `Laden des Geländes abgebrochen: ${loaded} von ${total} Kacheln.`,
    strokeLimit: "Der Pinselstrich ist zu groß. Verwende einen kleineren Radius oder einen kürzeren Strich.",
    retry: "Erneut versuchen",
    cancel: "Laden abbrechen",
  },
} as const;

/** 🗣️ The words of `locale`; a locale without words reads every language, since none is the default. */
function localized(locale: string, text: (language: Language) => string): string {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  if (primary === "en" || primary === "de") return text(primary);
  const english = text("en");
  return english && `${english} | ${text("de")}`;
}

export function terrainLoadActionLabel(action: "retry" | "cancel", locale: string): string {
  return localized(locale, (language) => TEXTS[language][action]);
}

function noticeText(status: TerrainLoadStatus, language: Language): { readonly progress: string; readonly alert: string } {
  const texts = TEXTS[language];
  if (status.kind === "engine") return { progress: texts.engine, alert: "" };
  if (status.kind === "failed") return { progress: "", alert: status.failure === "engine" ? texts.engineFailed : texts[status.failure] };
  const number = (value: number) => NUMBERS[language].format(value);
  const { total, loaded, failed, retrying, stopped } = status;
  const progress = loaded + failed >= total
    ? ""
    : stopped
      ? texts.stopped(number(loaded), number(total))
      : [texts.loading(number(loaded), number(total)), retrying ? texts.retrying(retrying, number(retrying)) : ""].filter(Boolean).join(" ");
  const alert = [failed ? texts.failed(failed, number(failed), number(total)) : "", status.pick ? texts.pick : "", status.strokeLimited ? texts.strokeLimit : ""].filter(Boolean).join(" ");
  return { progress, alert };
}

export function terrainLoadNotice(status: TerrainLoadStatus, locale: string): TerrainLoadNotice {
  const tiles = status.kind === "tiles" ? status : null;
  const pending = tiles ? tiles.total - tiles.loaded - tiles.failed : 0;
  return {
    progress: localized(locale, (language) => noticeText(status, language).progress),
    alert: localized(locale, (language) => noticeText(status, language).alert),
    retry: tiles ? tiles.failed > 0 || tiles.retrying > 0 || (tiles.stopped && pending > 0) : status.kind === "failed" && status.failure === "engine",
    cancel: pending > 0 && !tiles!.stopped,
  };
}

export type TerrainElevationPick = { readonly position?: readonly [number, number, number]; readonly sample: readonly [number, number]; readonly coordinates: readonly [number, number] };

/** 🎯️ The session's pick answer: a hit, `null` for a miss, `undefined` when it cannot be read. */
export function parseTerrainPick(raw: string): TerrainElevationPick | null | undefined {
  const pair = (value: unknown): boolean => Array.isArray(value) && value.length === 2 && value.every(Number.isFinite);
  try {
    const pick = JSON.parse(raw) as TerrainElevationPick | null;
    if (pick === null) return null;
    return pair(pick.sample) && pair(pick.coordinates) ? pick : undefined;
  } catch {
    return undefined;
  }
}

export type TerrainStatusStore = ReturnType<typeof createTerrainStatusStore>;

export function createTerrainStatusStore() {
  let status: TerrainLoadStatus | null = null;
  let controls: TerrainLoadControls | null = null;
  const listeners = new Set<() => void>();
  const publish = (next: TerrainLoadStatus | null): void => {
    if (JSON.stringify(status) === JSON.stringify(next)) return;
    status = next;
    for (const listener of listeners) listener();
  };
  return {
    get: (): TerrainLoadStatus | null => status,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    publish,
    bind: (next: TerrainLoadControls): (() => void) => {
      controls = next;
      return () => {
        if (controls !== next) return;
        controls = null;
        publish(null);
      };
    },
    retry: (): void => controls?.retry(),
    cancel: (): void => controls?.cancel(),
  };
}
