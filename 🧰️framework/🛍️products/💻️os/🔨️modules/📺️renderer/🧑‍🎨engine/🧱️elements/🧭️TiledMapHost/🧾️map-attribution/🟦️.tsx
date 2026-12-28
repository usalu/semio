/** 🧾️ TiledMapHost attribution: the legally required credits of the tile sources a render mode draws. */
import { SharedBorderRow, useLabel } from "@semio-tech/ui-react";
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

/** 🔎️ The online place search source, asked only when the person chooses it. @see https://photon.komoot.io */
export const MAP_GEOCODER_SOURCE = { name: "Photon (komoot.io)", endpoint: "https://photon.komoot.io/api/" } as const;

/** 🗂️ The credits of the sources drawn in `renderMode`: OpenStreetMap raster, OpenFreeMap vector, or both. */
export function mapCredits(renderMode: MapRenderMode): readonly MapCredit[] {
  if (renderMode === "image") return RASTER_CREDITS;
  return renderMode === "vector" ? VECTOR_CREDITS : [...RASTER_CREDITS, ...VECTOR_CREDITS];
}

function CreditLink({ credit }: { credit: MapCredit }) {
  const translated = useLabel("labelKey" in credit ? credit.labelKey : undefined);
  return (
    <a data-shared-border-cell="" href={credit.href} target="_blank" rel="noopener noreferrer" className="max-w-full px-single py-1 text-right underline underline-offset-2 [overflow-wrap:anywhere]">
      {"name" in credit ? credit.name : translated}
    </a>
  );
}

/** 🧾️ The always visible credit chip in the map's lower right corner, below the readout. */
export function MapAttribution({ renderMode }: { renderMode: MapRenderMode }) {
  const label = useLabel("ui.map.attribution");
  return (
    <SharedBorderRow overlay="menu" wrap role="group" data-map-credits="" aria-label={label} className={`pointer-events-auto min-h-0 max-h-[35%] max-w-full overflow-y-auto overscroll-contain text-[0.625rem] text-muted-foreground select-text contrast-more:text-foreground [[data-contrast=more]_&]:text-foreground ${MAP_CHIP_CONTRAST_CLASS}`}>
      {mapCredits(renderMode).map((credit) => <CreditLink key={"name" in credit ? credit.name : credit.labelKey} credit={credit} />)}
    </SharedBorderRow>
  );
}
