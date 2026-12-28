/** 🪧️ The line of values under the cursor; it is read on demand and never announced while the pointer moves. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import { useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { terrainReadoutText, type TerrainReadoutStore } from "../🟦️.ts";

export function WorldTerrainReadoutLine({ store, locale }: { readonly store: TerrainReadoutStore; readonly locale: string }) {
  const readout = useSyncExternalStore(store.subscribe, store.get, store.get);
  if (!readout) return null;
  const { label, values } = terrainReadoutText(readout, locale);
  return (
    <SharedBorderRow as="dl" wrap framed={false} data-slot="terrain-readout" aria-label={label} className="m-0 w-full shrink-0 text-xs">
      {values.map(([name, value]) => (
        <div key={name} data-shared-border-cell="" className="flex min-w-0 flex-wrap justify-between px-single py-1">
          <dt className="pe-single text-muted-foreground">{name}</dt>
          <dd className="m-0 tabular-nums">{value}</dd>
        </div>
      ))}
    </SharedBorderRow>
  );
}
