/** 🧾️ TiledMapHost attribution: the legally required credits of the tile sources a render mode draws. */
import { Surface, useLabel } from "@semio-tech/ui-react";
import type { MapRenderMode } from "../📐️map-parsing/🟦️.ts";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";

const OSM_COPYRIGHT_URL = "https://www.openstreetmap.org/copyright";

/** 📜️ One credit link: a proper name shown verbatim, or a translated label key. */
export type MapCredit = { readonly href: string } & ({ readonly name: string } | { readonly labelKey: "ui.map.attributionContributors" | "ui.map.attributionData" });

const RASTER_CREDITS: readonly MapCredit[] = [{ href: OSM_COPYRIGHT_URL, labelKey: "ui.map.attributionContributors" }];
const VECTOR_CREDITS: readonly MapCredit[] = [
  { href: "https://openfreemap.org", name: "OpenFreeMap" },
  { href: "https://www.openmaptiles.org", name: "© OpenMapTiles" },
  { href: OSM_COPYRIGHT_URL, labelKey: "ui.map.attributionData" },
];

/** 🗂️ The credits of the sources drawn in `renderMode`: OpenStreetMap raster, OpenFreeMap vector, or both. */
export function mapCredits(renderMode: MapRenderMode): readonly MapCredit[] {
  if (renderMode === "image") return RASTER_CREDITS;
  return renderMode === "vector" ? VECTOR_CREDITS : [...RASTER_CREDITS, ...VECTOR_CREDITS];
}

function CreditLink({ credit }: { credit: MapCredit }) {
  const translated = useLabel("labelKey" in credit ? credit.labelKey : undefined);
  return (
    <a href={credit.href} target="_blank" rel="noopener noreferrer" className="underline underline-offset-2 focus-visible:outline-2 focus-visible:outline-ring">
      {"name" in credit ? credit.name : translated}
    </a>
  );
}

/** 🧾️ The always visible credit chip in the map's lower right corner. */
export function MapAttribution({ renderMode }: { renderMode: MapRenderMode }) {
  const label = useLabel("ui.map.attribution");
  return (
    <Surface overlay level="menu" fill="glass" data-glass-chip="" role="group" aria-label={label} className={`absolute right-1 bottom-[calc(var(--window-chrome-bottom-end,0px)+0.25rem)] z-10 flex max-w-[calc(100%-0.5rem)] flex-wrap justify-end gap-x-2 px-1.5 py-0.5 text-[0.625rem] text-muted-foreground select-text contrast-more:text-foreground [[data-contrast=more]_&]:text-foreground ${MAP_CHIP_CONTRAST_CLASS}`}>
      {mapCredits(renderMode).map((credit) => <CreditLink key={"name" in credit ? credit.name : credit.labelKey} credit={credit} />)}
    </Surface>
  );
}
