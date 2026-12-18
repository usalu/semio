// #region 🧲️Header
// 💻️ framework/ui/elements/📶️Progress/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { SharedBorderRowCell, type SharedBorderRowCellProps } from "../🪢️SharedBorderRow/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 📶️Progress
/** 📶️ Props of {@link Progress}: `value` of `max`, or no `value` while the amount of work is unknown. `label` names the bar; `valueText` is the visible count shown beside it (and read as its value text). */
export interface ProgressProps extends Omit<SharedBorderRowCellProps, "children"> {
  readonly label: string;
  readonly value?: number;
  readonly max?: number;
  readonly valueText?: string;
}

/**
 * 📶️ A native `<progress>` with square ends in one {@link SharedBorderRowCell}: the label names it for assistive technology, the count sits at the cell's end. Put it in a row beside other cells to share their hairline.
 *
 * @see https://html.spec.whatwg.org/multipage/form-elements.html#the-progress-element
 */
export function Progress({ label, value, max = 1, valueText, className, ...props }: ProgressProps) {
  return (
    <SharedBorderRowCell {...props} data-slot="progress" className={cn("flex-1 gap-double", className)}>
      <progress data-slot="progress-bar" aria-label={label} aria-valuetext={valueText} value={value} max={max} className="min-w-0 flex-1" />
      {valueText ? <span data-slot="progress-value" className="shrink-0 text-xs tabular-nums text-muted-foreground">{valueText}</span> : null}
    </SharedBorderRowCell>
  );
}
// #endregion 📶️Progress
