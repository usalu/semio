/** 🪧️ The north arrow that turns with the camera (click: north up) and the buttons for the top, north, east, south and west view, each with its key. */
import { useEffect, useSyncExternalStore, type RefObject } from "../../../⚛️react-port/🟦️.ts";
import { editorCanvasOwnsKey } from "../../../⌨️editor-input/🟦️.ts";
import { TERRAIN_VIEW_KEYS, terrainViewForKey, type TerrainCompassStore, type TerrainViewId } from "../🟦️.ts";

const TEXTS = {
  en: { views: "Map views", north: "North up", heading: (degrees: string) => `View faces ${degrees}°`, labels: { top: "Top", north: "N", east: "E", south: "S", west: "W" }, names: { top: "View from above", north: "Look north", east: "Look east", south: "Look south", west: "Look west" } },
  de: { views: "Ansichten", north: "Norden oben", heading: (degrees: string) => `Blickrichtung ${degrees}°`, labels: { top: "Oben", north: "N", east: "O", south: "S", west: "W" }, names: { top: "Ansicht von oben", north: "Blick nach Norden", east: "Blick nach Osten", south: "Blick nach Süden", west: "Blick nach Westen" } },
} as const;

type Language = keyof typeof TEXTS;

const BUTTON = "pointer-events-auto flex h-11 min-w-11 items-center justify-center bg-background/90 px-1 text-xs text-foreground hover:bg-muted focus-visible:outline focus-visible:outline-2";
const VIEWS = ["top", "north", "east", "south", "west"] as const;

export function WorldTerrainCompass({ store, locale, hostRef, keyBound }: { readonly store: TerrainCompassStore; readonly locale: string; readonly hostRef: RefObject<HTMLElement | null>; readonly keyBound?: (event: KeyboardEvent) => boolean }) {
  const heading = useSyncExternalStore(store.subscribe, store.heading, store.heading);
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  const spoken: readonly Language[] = primary === "en" || primary === "de" ? [primary] : ["en", "de"];
  const each = (text: (language: Language) => string): string => [...new Set(spoken.map(text))].join(" / ");

  useEffect(() => {
    const keyDown = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey || event.defaultPrevented || keyBound?.(event) || !editorCanvasOwnsKey(hostRef.current, event)) return;
      const view = terrainViewForKey(event.key);
      if (!view) return;
      event.preventDefault();
      store.fly(view);
    };
    document.addEventListener("keydown", keyDown);
    return () => document.removeEventListener("keydown", keyDown);
  }, [store, hostRef, keyBound]);

  const button = (view: TerrainViewId) => ({ type: "button" as const, className: BUTTON, "aria-keyshortcuts": TERRAIN_VIEW_KEYS[view], onClick: () => store.fly(view) });
  const north = `${each((language) => TEXTS[language].north)}. ${each((language) => TEXTS[language].heading(String(heading)))}`;
  return (
    <div data-slot="terrain-compass" role="group" aria-label={each((language) => TEXTS[language].views)} className="flex max-w-full flex-wrap justify-end gap-px" onPointerDown={(event) => event.stopPropagation()}>
      {VIEWS.map((view) => (
        <button key={view} {...button(view)} aria-label={each((language) => TEXTS[language].names[view])} title={`${each((language) => TEXTS[language].names[view])} (${TERRAIN_VIEW_KEYS[view]})`}>{each((language) => TEXTS[language].labels[view])}</button>
      ))}
      <button {...button("north-up")} aria-label={north} title={`${each((language) => TEXTS[language].north)} (${TERRAIN_VIEW_KEYS["north-up"]})`}>
        <svg aria-hidden="true" viewBox="-12 -12 24 24" className="size-8" style={{ transform: `rotate(${-heading}deg)` }} data-heading={heading}>
          <path d="M0 -11 L4 0 L-4 0 Z" fill="#d81b3c" />
          <path d="M0 11 L4 0 L-4 0 Z" fill="currentColor" fillOpacity="0.45" />
          <text x="0" y="-1" textAnchor="middle" fontSize="7" fontWeight="bold" fill="currentColor" stroke="var(--color-background, #fff)" strokeWidth="2" paintOrder="stroke">N</text>
        </svg>
      </button>
    </div>
  );
}
