/** 🔍️ TiledMapHost place finder: a combobox over the pickable features that lists the matches to choose from. */
import { useId, useMemo, useState } from "../../⚛️react-port/🟦️.ts";
import { Surface, useLabel } from "@semio-tech/ui-react";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";
import { rankPlaces, type MapPlace } from "../🔎️place-search/🟦️.ts";

/** 📍️ One place the finder offers; `kind` is its pickable granularity. */
export type MapFinderPlace = MapPlace & { readonly kind: string };

const SHOWN_PLACES = 8;

/** 🔍️ Arrow keys move through the matches, Enter picks one, Escape closes the list and then clears the query. */
export function MapPlaceFinder({ places, onPick }: { places: readonly MapFinderPlace[]; onPick: (place: MapFinderPlace) => void }) {
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const listId = useId();
  const matches = useMemo(() => rankPlaces(query, places), [query, places]);
  const shown = matches.slice(0, SHOWN_PLACES);
  const expanded = open && shown.length > 0;
  const current = Math.min(active, shown.length - 1);
  const label = useLabel("ui.map.placeSearch");
  const countLabel = useLabel("ui.map.placeMatches", { count: matches.length });
  const noneLabel = useLabel("ui.map.noPlaceMatches");
  const pick = (place: MapFinderPlace) => {
    setOpen(false);
    setQuery(place.captions[0] ?? place.id);
    onPick(place);
  };
  return (
    <Surface overlay level="menu" fill="glass" data-glass-chip="" data-map-place-finder="" className={`absolute top-[calc(var(--window-chrome-top-end,0px)+0.25rem)] right-1 z-20 flex w-56 @max-md:w-full max-w-[calc(100%-0.5rem)] flex-col text-xs select-text ${MAP_CHIP_CONTRAST_CLASS}`}>
      <input
        type="search"
        role="combobox"
        aria-label={label}
        aria-autocomplete="list"
        aria-expanded={expanded}
        aria-controls={listId}
        aria-activedescendant={expanded ? `${listId}-${current}` : undefined}
        placeholder={label}
        value={query}
        className="min-h-6 w-full min-w-0 bg-transparent px-2 py-1 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring [@media(pointer:coarse)]:min-h-[44px]"
        onChange={(event) => {
          setQuery(event.target.value);
          setActive(0);
          setOpen(true);
        }}
        onBlur={() => setOpen(false)}
        onKeyDown={(event) => {
          if (event.nativeEvent.isComposing) return;
          if ((event.key === "ArrowDown" || event.key === "ArrowUp") && shown.length > 0) {
            event.preventDefault();
            setOpen(true);
            setActive(!expanded ? 0 : (current + (event.key === "ArrowDown" ? 1 : shown.length - 1)) % shown.length);
          } else if (event.key === "Enter" && expanded) {
            event.preventDefault();
            pick(shown[current]!);
          } else if (event.key === "Escape") {
            event.preventDefault();
            if (expanded) setOpen(false);
            else setQuery("");
          }
        }}
      />
      <ul id={listId} role="listbox" aria-label={label} hidden={!expanded}>
        {expanded
          ? shown.map((place, index) => (
              <li
                key={`${place.kind}/${place.id}`}
                id={`${listId}-${index}`}
                role="option"
                aria-selected={index === current}
                className="min-h-6 cursor-pointer truncate px-2 py-1 aria-selected:bg-accent aria-selected:text-accent-foreground forced-colors:aria-selected:bg-[Highlight] forced-colors:aria-selected:text-[HighlightText] [@media(pointer:coarse)]:min-h-[44px]"
                onPointerDown={(event) => event.preventDefault()}
                onClick={() => pick(place)}
              >
                {place.captions[0] ?? place.id}
              </li>
            ))
          : null}
      </ul>
      <p role="status" aria-live="polite" className={query.trim() !== "" && matches.length === 0 ? "px-2 py-1" : "sr-only"}>
        {query.trim() === "" ? "" : matches.length === 0 ? noneLabel : expanded ? countLabel : ""}
      </p>
    </Surface>
  );
}
