/** 🌳️ What the phone overview loads only for the conditions: the "Season and place" panel, closed, and the live tile of the plants that takes the place of their prebuilt still.
 *
 * @see ../🟦️.tsx — the phone overview
 */
import { useEffect, useMemo, type ReactElement } from "react";
import type { CategoryId } from "@teaching/staffage";
import { categoryPicks } from "../../⚙️config/🟦️.ts";
import { useArchive, useRows } from "../../🧭️context/🟦️.tsx";
import { RowPreview } from "../../🖼️previews/🟦️.tsx";
import { usePreviewViewpoint } from "../../🔭️viewpoints/🪝️preference/🟦️.tsx";
import { SeasonPanel } from "../../🌍️conditions/🎛️panel/🟦️.tsx";

/** 🎛️ The panel behind its closed disclosure. */
export function PhoneSeasonPanel(): ReactElement {
  return <SeasonPanel open={false} />;
}

/** 🌿️ The first plants of a category as they look in the conditions; only they are loaded. */
export function SeasonalTile({ category }: { readonly category: CategoryId }): ReactElement {
  const { catalog } = useArchive();
  const { manifest, rows } = useRows();
  const [viewpoint] = usePreviewViewpoint();
  const picks = useMemo(() => categoryPicks(manifest?.entries ?? [], category, true), [manifest, category]);
  useEffect(() => void catalog.loadManifest(), [catalog]);
  useEffect(() => {
    const controller = new AbortController();
    for (const pick of picks) void catalog.loadPreview(pick, controller.signal);
    return () => controller.abort();
  }, [catalog, picks]);
  return (
    <span data-season-tile={category} className="flex h-full w-full">
      {picks.map((pick) => {
        const row = rows.find((candidate) => candidate.entry.id === pick.id);
        return row === undefined ? null : <span key={pick.id} className="min-w-0 flex-1"><RowPreview row={row} viewpoint={viewpoint} compact /></span>;
      })}
    </span>
  );
}
