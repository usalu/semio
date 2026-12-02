// #region 🔌️Adapters
import * as React from "react";
import { SharedBorderRow, SharedBorderRowCell, UI_MOBILE_MEDIA_QUERY, useMediaQuery } from "@semio-tech/ui-react";
// #endregion 🔌️Adapters

/** 📊️ One labelled figure of {@link StatTiles}. */
export interface StatTile {
  readonly label: string;
  readonly value: React.ReactNode;
}

/** 📊️ A set of labelled figures as ONE full-bleed band (only its bottom line is its own; the page edges and the band above own the rest): rows share single hairlines and the final figures fill the available width.
 *
 * @see ../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx */
export function StatTiles({ tiles, columns, "data-slot": slot = "admin-stat-tiles" }: { readonly tiles: readonly StatTile[]; readonly columns: number; readonly "data-slot"?: string }): React.ReactElement {
  const compact = useMediaQuery(UI_MOBILE_MEDIA_QUERY);
  const rowSize = compact ? Math.min(columns, 2) : columns;
  const rows: StatTile[][] = [];
  for (let index = 0; index < tiles.length; index += rowSize) rows.push(tiles.slice(index, index + rowSize));
  return (
    <SharedBorderRow orientation="vertical" edges={["bottom"]} data-slot={slot}>
      {rows.map((row, rowIndex) => (
        <SharedBorderRow key={rowIndex}>
          {row.map((tile) => (
            <SharedBorderRowCell key={tile.label} className="min-w-0 flex-1 flex-col items-start justify-start gap-single p-single" data-slot="admin-stat-tile">
              <span className="text-sm text-muted-foreground">{tile.label}</span>
              <span className="max-w-full [overflow-wrap:anywhere] text-lg font-semibold text-emphasized">{tile.value}</span>
            </SharedBorderRowCell>
          ))}
        </SharedBorderRow>
      ))}
    </SharedBorderRow>
  );
}
