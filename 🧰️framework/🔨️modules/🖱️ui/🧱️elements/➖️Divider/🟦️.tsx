// #region 🧲️Header
// 💻️ framework/ui/elements/➖️Divider/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { SharedBorderRowCell, type SharedBorderRowCellProps } from "../🪢️SharedBorderRow/🟦️.tsx";
// #endregion 🔌️Adapters

// #region ➖️Divider
/** ➖️ Props of {@link Divider}: the direction of the row it separates, and an optional single glyph. */
export interface DividerProps extends Omit<SharedBorderRowCellProps, "children"> {
  readonly orientation?: "horizontal" | "vertical";
  readonly glyph?: React.ReactNode;
}

/** ➖️ A separator cell of a {@link SharedBorderRow}: it shares the hairlines of its neighbours, so the row reads as two groups, and replaces a `·` typed between words. `orientation` is the direction of the separating line. */
export function Divider({ orientation = "vertical", glyph, className, ...props }: DividerProps) {
  return (
    <SharedBorderRowCell {...props} data-slot="divider" role="separator" aria-orientation={orientation} className={cn("shrink-0 justify-center px-single text-muted-foreground", className)}>
      {glyph ? <span aria-hidden="true">{glyph}</span> : null}
    </SharedBorderRowCell>
  );
}
// #endregion ➖️Divider
