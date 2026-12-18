// #region 🧲️Header
// 💻️ framework/ui/elements/🔢️StatCell/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { SharedBorderRowCell, type SharedBorderRowCellProps } from "../🪢️SharedBorderRow/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🔢️StatCell
/** 🔢️ Props of {@link StatCell}: a muted `label` above a `value`. */
export interface StatCellProps extends Omit<SharedBorderRowCellProps, "children"> {
  readonly label: React.ReactNode;
  readonly value: React.ReactNode;
}

/** 🔢️ One metric as a cell of a {@link SharedBorderRow}: label over value, equal cells of a row share their hairlines. */
export function StatCell({ label, value, className, ...props }: StatCellProps) {
  return (
    <SharedBorderRowCell {...props} data-slot="stat-cell" role="group" className={cn("flex-1 flex-col items-start gap-0", className)}>
      <span data-slot="stat-cell-label" className="text-xs text-muted-foreground">{label}</span>
      <span data-slot="stat-cell-value" className="text-sm tabular-nums text-foreground">{value}</span>
    </SharedBorderRowCell>
  );
}
// #endregion 🔢️StatCell
