/** 🪧️ The line of values under the cursor; it is read on demand and never announced while the pointer moves. */
import { useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { terrainReadoutText, type TerrainReadoutStore } from "../🟦️.ts";

export function WorldTerrainReadoutLine({ store, locale }: { readonly store: TerrainReadoutStore; readonly locale: string }) {
  const readout = useSyncExternalStore(store.subscribe, store.get, store.get);
  if (!readout) return null;
  const { label, values } = terrainReadoutText(readout, locale);
  return (
    <dl data-slot="terrain-readout" aria-label={label} className="m-0 flex w-fit max-w-full flex-wrap gap-x-2 bg-background/90 px-2 py-1 text-xs text-foreground">
      {values.map(([name, value]) => (
        <div key={name} className="flex gap-1">
          <dt className="text-muted-foreground">{name}</dt>
          <dd className="m-0 tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
