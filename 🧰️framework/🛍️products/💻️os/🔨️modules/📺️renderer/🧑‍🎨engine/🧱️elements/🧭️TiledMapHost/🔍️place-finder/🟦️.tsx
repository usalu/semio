/** 🔍️ TiledMapHost place finder: a combobox over the pickable features of the document, coordinates typed as text and, only on request, an online geocoder. */
import { useId, useLayoutEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, useLabel, useUiTranslation } from "@semio-tech/ui-react";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";
import { parseMapCoordinates, rankPlaces, type MapPlace } from "../🔎️place-search/🟦️.ts";
import { formatCoordinate } from "../📏️map-geodesy/🟦️.ts";
import type { MapExtent, MapGeocoder, MapGeocoderFailure, MapGeocoderPlace } from "../🌐️geocoder/🟦️.ts";
import { useMapOnlineSearch } from "../🔭️online-search/🟦️.ts";
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";

/** 📍️ One place the finder offers; `kind` is its pickable granularity. */
export type MapFinderPlace = MapPlace & { readonly kind: string };
/** 🎯️ A place outside the document to move to and mark. */
export type MapPlaceTarget = { readonly label: string; readonly at: MapLonLat; readonly extent: MapExtent | null };

type Entry =
  | { readonly type: "coordinates"; readonly key: string; readonly at: MapLonLat }
  | { readonly type: "own"; readonly key: string; readonly place: MapFinderPlace }
  | { readonly type: "online"; readonly key: string }
  | { readonly type: "result"; readonly key: string; readonly place: MapGeocoderPlace };

const SHOWN_PLACES = 8;
const LONGEST_QUERY = 200;
const FAILURE_LABELS = { offline: "ui.map.searchOffline", rateLimited: "ui.map.searchRateLimited", timeout: "ui.map.searchTimeout", unavailable: "ui.map.searchUnavailable" } as const satisfies Record<MapGeocoderFailure, string>;
const OPTION_CLASS = "min-h-6 cursor-pointer [overflow-wrap:anywhere] px-single py-1 aria-selected:bg-accent aria-selected:text-accent-foreground forced-colors:aria-selected:bg-[Highlight] forced-colors:aria-selected:text-[HighlightText] [@media(pointer:coarse)]:min-h-[44px]";

type MapPlaceFinderProps = {
  readonly places: readonly MapFinderPlace[];
  readonly onPick: (place: MapFinderPlace) => void;
  readonly onLocate?: (target: MapPlaceTarget) => void;
  readonly geocoder?: MapGeocoder;
  readonly viewCentre?: () => MapLonLat | null;
};

/** 🔍️ Arrow keys move through the entries, Enter picks one, Escape stops a search, closes the list and then clears the query. The online entry is never preselected. */
export function MapPlaceFinder({ places, onPick, onLocate, geocoder, viewCentre }: MapPlaceFinderProps) {
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState<number | null>(null);
  const listId = useId();
  const listRef = useRef<HTMLUListElement>(null);
  const language = useUiTranslation().i18n.resolvedLanguage!;
  const online = useMapOnlineSearch(geocoder);
  const wanted = query.trim();
  const matches = useMemo(() => rankPlaces(query, places), [query, places]);
  const coordinates = useMemo(() => (onLocate ? parseMapCoordinates(query) : null), [onLocate, query]);
  const results = online.state.status === "answered" && "places" in online.state ? online.state.places : null;
  const failure = online.state.status === "answered" && "failure" in online.state ? online.state.failure : null;
  const searching = online.state.status === "searching";
  const entries = useMemo<readonly Entry[]>(() => {
    if (results) return results.map((place) => ({ type: "result", key: `result/${place.id}`, place }));
    if (searching) return [];
    return [
      ...(coordinates ? [{ type: "coordinates" as const, key: "coordinates", at: coordinates }] : []),
      ...matches.slice(0, SHOWN_PLACES).map((place) => ({ type: "own" as const, key: `${place.kind}/${place.id}`, place })),
      ...(geocoder && onLocate && wanted !== "" && !coordinates ? [{ type: "online" as const, key: "online" }] : []),
    ];
  }, [coordinates, geocoder, matches, onLocate, results, searching, wanted]);
  const expanded = open && entries.length > 0;
  const current = active === null ? (entries[0] && entries[0].type !== "online" ? 0 : -1) : Math.min(active, entries.length - 1);
  const empty = wanted !== "" && matches.length === 0 && !coordinates && online.state.status === "idle";
  useLayoutEffect(() => {
    const list = listRef.current;
    const item = list?.children[current];
    if (!expanded || !list || !(item instanceof HTMLElement)) return;
    if (item.offsetTop < list.scrollTop) list.scrollTop = item.offsetTop;
    else if (item.offsetTop + item.offsetHeight > list.scrollTop + list.clientHeight) list.scrollTop = item.offsetTop + item.offsetHeight - list.clientHeight;
  }, [expanded, current, entries]);
  const label = useLabel("ui.map.placeSearch");
  const countLabel = useLabel("ui.map.placeMatches", { count: matches.length });
  const noneLabel = useLabel("ui.map.noPlaceMatches");
  const onlineLabel = useLabel("ui.map.searchOnline", { query: wanted });
  const noteLabel = useLabel("ui.map.searchOnlineNote", { service: geocoder?.service ?? "" });
  const coordinatesLabel = useLabel("ui.map.goToCoordinates", { value: coordinates ? formatCoordinate(coordinates, language) : "" });
  const searchingLabel = useLabel("ui.map.searchingOnline");
  const cancelLabel = useLabel("ui.map.cancelSearch");
  const resultCountLabel = useLabel("ui.map.onlineMatches", { count: results?.length ?? 0 });
  const noResultLabel = useLabel("ui.map.noOnlineMatches");
  const failureLabel = useLabel(FAILURE_LABELS[failure ?? "unavailable"]);

  const locate = (target: MapPlaceTarget, text: string) => {
    setOpen(false);
    setQuery(text);
    onLocate?.(target);
  };
  const pick = (entry: Entry) => {
    if (entry.type === "online") {
      setActive(null);
      online.ask(wanted, { language, near: viewCentre?.() ?? null });
    } else if (entry.type === "coordinates") locate({ label: formatCoordinate(entry.at, language), at: entry.at, extent: null }, query);
    else if (entry.type === "result") {
      setOpen(false);
      onLocate?.({ label: entry.place.name, at: entry.place.at, extent: entry.place.extent });
    } else {
      setOpen(false);
      setQuery(entry.place.captions[0] ?? entry.place.id);
      onPick(entry.place);
    }
  };
  const status = searching ? searchingLabel : failure ? failureLabel : results ? (results.length ? resultCountLabel : noResultLabel) : wanted === "" ? "" : empty ? noneLabel : expanded ? countLabel : "";
  const shownStatus = searching || failure !== null || (results !== null && results.length === 0) || empty;
  return (
    <SharedBorderRow overlay="menu" orientation="vertical" data-map-place-finder="" onBlur={(event: React.FocusEvent) => { if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOpen(false); }} className={`pointer-events-auto z-10 w-56 max-w-full overflow-y-auto overscroll-contain text-xs select-text ${expanded ? "min-h-12 pointer-coarse:min-h-[88px]" : "min-h-6 pointer-coarse:min-h-[44px]"} ${MAP_CHIP_CONTRAST_CLASS}`}>
      <input
        data-shared-border-cell=""
        type="search"
        role="combobox"
        aria-label={label}
        aria-autocomplete="list"
        aria-expanded={expanded}
        aria-controls={listId}
        aria-activedescendant={expanded && current >= 0 ? `${listId}-${current}` : undefined}
        placeholder={label}
        maxLength={LONGEST_QUERY}
        value={query}
        className="min-h-6 w-full min-w-0 shrink-0 bg-transparent px-single py-1 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring [@media(pointer:coarse)]:min-h-[44px]"
        onChange={(event) => {
          online.reset();
          setQuery(event.target.value.slice(0, LONGEST_QUERY));
          setActive(null);
          setOpen(true);
        }}
        onKeyDown={(event) => {
          if (event.nativeEvent.isComposing) return;
          if ((event.key === "ArrowDown" || event.key === "ArrowUp") && entries.length > 0) {
            event.preventDefault();
            setOpen(true);
            const down = event.key === "ArrowDown";
            setActive(!expanded ? 0 : current < 0 ? (down ? 0 : entries.length - 1) : (current + (down ? 1 : entries.length - 1)) % entries.length);
          } else if (event.key === "Enter" && expanded && current >= 0) {
            event.preventDefault();
            pick(entries[current]!);
          } else if (event.key === "Escape") {
            event.preventDefault();
            if (searching) online.reset();
            else if (expanded) setOpen(false);
            else {
              online.reset();
              setQuery("");
            }
          }
        }}
      />
      <ul ref={listRef} data-shared-border-cell="" data-shared-border-cells="" data-orientation="vertical" className="relative m-0 min-h-0 list-none overflow-y-auto overscroll-contain p-0" id={listId} role="listbox" aria-label={label} hidden={!expanded}>
        {expanded
          ? entries.map((entry, index) => (
              <li
                key={entry.key}
                id={`${listId}-${index}`}
                data-shared-border-cell=""
                data-map-place-entry={entry.type}
                role="option"
                aria-selected={index === current}
                className={entry.type === "online" ? `${OPTION_CLASS} border-t-2 border-border` : OPTION_CLASS}
                onPointerDown={(event) => event.preventDefault()}
                onClick={() => pick(entry)}
              >
                {entry.type === "own" ? (entry.place.captions[0] ?? entry.place.id) : entry.type === "coordinates" ? coordinatesLabel : entry.type === "online" ? (
                  <>
                    <span className="block underline underline-offset-2">{onlineLabel}</span>
                    <span className="block text-[0.625rem] opacity-80">{noteLabel}</span>
                  </>
                ) : (
                  <>
                    <span className="block">{entry.place.name}</span>
                    {entry.place.detail ? <span className="block text-[0.625rem] opacity-80">{entry.place.detail}</span> : null}
                  </>
                )}
              </li>
            ))
          : null}
      </ul>
      <p role="status" aria-live="polite" data-shared-border-cell={shownStatus ? "" : undefined} className={shownStatus ? "shrink-0 px-single py-1 [overflow-wrap:anywhere]" : "sr-only"}>
        {status}
      </p>
      {searching ? (
        <button type="button" data-shared-border-cell="" data-map-search-cancel="" onClick={online.reset} className="min-h-6 shrink-0 cursor-pointer px-single py-1 underline hover:bg-muted [@media(pointer:coarse)]:min-h-[44px]">
          {cancelLabel}
        </button>
      ) : null}
    </SharedBorderRow>
  );
}
