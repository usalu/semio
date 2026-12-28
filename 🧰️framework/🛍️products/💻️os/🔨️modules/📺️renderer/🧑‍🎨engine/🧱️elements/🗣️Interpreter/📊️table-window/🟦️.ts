/** 📊️ The windowed table rules: next row and column, cell picks, scroll offsets, viewport row cap and the column template.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { TABLE_COLUMN_WINDOW_WIDTH_PX, tableInlineSignV1 } from "../🪟️tree-windows/🟦️.ts";

//#region 🔖️UiInterpreter
//#region 📊️TableWindow
/** 📏️ Stable leading track for an authored row header. */
export const TABLE_ROW_HEADER_WIDTH_PX = 64;
const coordinate = (value: unknown): value is number => typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 0xffffffff;
const fixedCount = (value: unknown, available: number) => coordinate(value) && value <= available ? value : 0;

/** 🧊️ Validates fixed bands against the received slice and the keyboard target against the logical coordinate format. */
export function tableWindowLayoutV1(props: object, rows: number, columns: number) {
  const end = "keyboardEnd" in props ? props.keyboardEnd : null;
  return {
    frozenRows: fixedCount("frozenRows" in props ? props.frozenRows : 0, rows),
    frozenColumns: fixedCount("frozenColumns" in props ? props.frozenColumns : 0, columns),
    keyboardEnd: end && typeof end === "object" && "row" in end && "column" in end && coordinate(end.row) && coordinate(end.column) ? { row: end.row, column: end.column } : null,
  };
}

/** 📊️ Keys that move the active row of a windowed table, and how far. `page` is the viewport's own row
 * count, so PageDown lands on the row the reader sees at the bottom — the ARIA grid pattern's row
 * navigation over the table's WHOLE logical extent, not over the rows that happen to be materialised. */
export function tableWindowNextRowV1(key: string, current: number, total: number, page: number): number | null {
  if (total <= 0) return null;
  const last = total - 1;
  const clamp = (value: number) => Math.min(last, Math.max(0, value));
  switch (key) {
    case "ArrowDown":
      return clamp(current + 1);
    case "ArrowUp":
      return clamp(current - 1);
    case "PageDown":
      return clamp(current + Math.max(1, page));
    case "PageUp":
      return clamp(current - Math.max(1, page));
    case "Home":
      return 0;
    case "End":
      return last;
    default:
      return null;
  }
}

/** 📊️ The scroll position that brings logical row `index` fully into a viewport of `height` pixels at
 * `scrollTop`, rows pitched `rowPx` apart — unchanged when it already is. Spacers keep every row at
 * `index * rowPx` whether or not it is materialised, so this is exact for rows the host has not streamed. */
export function tableWindowScrollTopForRowV1(index: number, rowPx: number, scrollTop: number, height: number, frozen = 0): number {
  if (index < frozen) return scrollTop;
  const top = index * rowPx;
  if (top < scrollTop + frozen * rowPx) return Math.max(0, top - frozen * rowPx);
  if (top + rowPx > scrollTop + height) return Math.max(0, top + rowPx - height);
  return scrollTop;
}

/** 📊️ How many rows a windowed table's scroll viewport may show at most: the capacity the guest's short answers taught
 * (`learned`, {@link treeWindowServedRequestsV1}), else the one it taught before (a new `total` forgets the capacity
 * until the next short answer re-teaches it, and the viewport must not flash open meanwhile), while the list is longer
 * than that, one row short of it (a viewport scrolled between rows shows a partial row at each edge, and the served
 * window must cover both) — `null` = uncapped. A viewport taller than the rows the guest can materialise at once shows blank rows no
 * scroll reaches: the whole list fits the viewport, so the scroll range is a row or two, the window never moves, and
 * every row past the capacity stays unreachable by wheel, keyboard and screen reader alike (Home on hub 7800, 11 of 29
 * spaces, ticket 26/09/23 S18 §14c / C12). Capped, the viewport scrolls over the list and the window follows it.
 * Rows: `🖱️ui/🧬️contract/🧫️fixtures/🪟️tree-window-served.json` `tableViewportCaps`. */
export function tableWindowViewportCapRowsV1(learned: number | null, previous: number | null, total: number): number | null {
  const servable = learned ?? previous;
  return servable !== null && servable > 0 && servable < total ? Math.max(1, servable - 1) : null;
}

/** 📐 Row and action targets use the same pointer-dependent pitch. */
export function tableWindowRowPx(standard: number, coarse: boolean): number {
  return Math.max(Math.ceil(standard), coarse ? 44 : 24);
}

/** 📊️ Align header and body, reserving offscreen widths between pinned cells and actions. */
export function tableWindowColumnTemplate(columns: number, actions: number, leading: number, trailing: number, rowPx: number, frozen = 0): string {
  const track = (count: number, fill = false) => {
    const width = `${count * TABLE_COLUMN_WINDOW_WIDTH_PX}px`;
    return `minmax(${width}, ${fill ? "1fr" : width})`;
  };
  const tracks = Array.from({ length: columns }, (_, index) => track(1, !trailing && index === columns - 1));
  if (leading > 0) tracks.splice(Math.max(0, frozen), 0, track(leading));
  if (trailing > 0) tracks.push(track(trailing));
  if (actions > 0) tracks.push(`${actions * rowPx}px`);
  return tracks.join(" ");
}

/** 🧊️ Keep a whole scrollable cell available beside the pinned bands when the editor narrows. */
export function tablePinnedBandsV1(width: number, height: number, rowPx: number, gutter: number, rows: number, columns: number) {
  return {
    pinnedRows: height > 0 ? Math.min(rows, Math.max(0, Math.floor(height / rowPx) - 2)) : rows,
    pinnedColumns: width > 0 ? Math.min(columns, Math.max(0, Math.floor((width - gutter) / TABLE_COLUMN_WINDOW_WIDTH_PX) - 1)) : columns,
  };
}

/** 🧱 Keyboard and passive selection share the same sticky row and column boundaries. */
export function scrollTableCellV1(scroller: HTMLElement, row: number, column: number, rowPx: number, frozenRows: number, frozenColumns: number, gutter = 0): void {
  const sign = tableInlineSignV1(scroller);
  const left = tableWindowScrollLeftForColumnV1(column, TABLE_COLUMN_WINDOW_WIDTH_PX, sign * scroller.scrollLeft, scroller.clientWidth - gutter, frozenColumns);
  const top = tableWindowScrollTopForRowV1(row, rowPx, scroller.scrollTop, scroller.clientHeight - rowPx, frozenRows);
  scroller.scrollLeft = sign * left;
  scroller.scrollTop = top;
}

/** ↔️ Grid-column navigation over the complete logical extent. */
export function tableWindowNextColumnV1(key: string, current: number, total: number): number | null {
  if (total <= 0) return null;
  if (key === "ArrowRight") return Math.min(total - 1, current + 1);
  if (key === "ArrowLeft") return Math.max(0, current - 1);
  if (key === "Home") return 0;
  if (key === "End") return total - 1;
  return null;
}

/** ↔️ Horizontal counterpart of `tableWindowScrollTopForRowV1`. */
export function tableWindowScrollLeftForColumnV1(index: number, columnPx: number, scrollLeft: number, width: number, frozen = 0): number {
  if (index < frozen) return scrollLeft;
  const left = index * columnPx;
  if (left < scrollLeft + frozen * columnPx) return Math.max(0, left - frozen * columnPx);
  if (left + columnPx > scrollLeft + width) return Math.max(0, left + columnPx - width);
  return scrollLeft;
}
/** 🧭️ One cell of a pickable table: its logical position over the whole extent and the pick id its row's `cellIds` name. */
export type TablePickCellV1 = { readonly row: number; readonly column: number; readonly id: string };

/** 🧭️ The cell an arrow key steps to from `cell` inside `rows` x `columns` logical cells — clamped to the extent, `null` for any other key. */
export function tableWindowStepCellV1(key: string, cell: { readonly row: number; readonly column: number }, rows: number, columns: number, jump = false, end?: { readonly row: number; readonly column: number } | null): { readonly row: number; readonly column: number } | null {
  if (rows <= 0 || columns <= 0) return null;
  const clamp = (value: number, count: number) => Math.min(count - 1, Math.max(0, value));
  if (jump && key === "Home") return { row: 0, column: 0 };
  if (jump && key === "End") return { row: clamp(end?.row ?? rows - 1, rows), column: clamp(end?.column ?? columns - 1, columns) };
  switch (key) {
    case "ArrowDown":
      return { row: clamp(cell.row + 1, rows), column: cell.column };
    case "ArrowUp":
      return { row: clamp(cell.row - 1, rows), column: cell.column };
    case "ArrowRight":
      return { row: cell.row, column: clamp(cell.column + 1, columns) };
    case "ArrowLeft":
      return { row: cell.row, column: clamp(cell.column - 1, columns) };
    default:
      return null;
  }
}

/** 🧭️ The picks of the rectangle spanned by `anchor` and `focus`: every MATERIALISED cell inside it, in row-major order, plus both ends — a rectangle reaching rows the host has not streamed selects what the viewer sees and the ends it holds. Deduplicated by id. */
export function tablePickRectangleV1(anchor: TablePickCellV1, focus: TablePickCellV1, materialised: readonly TablePickCellV1[], granularity: string): readonly { readonly granularity: string; readonly id: string }[] {
  const top = Math.min(anchor.row, focus.row);
  const bottom = Math.max(anchor.row, focus.row);
  const left = Math.min(anchor.column, focus.column);
  const right = Math.max(anchor.column, focus.column);
  const inside = materialised.filter((cell) => cell.row >= top && cell.row <= bottom && cell.column >= left && cell.column <= right).sort((a, b) => a.row - b.row || a.column - b.column);
  const seen = new Set<string>();
  const targets: { readonly granularity: string; readonly id: string }[] = [];
  for (const cell of [...inside, anchor, focus]) {
    if (seen.has(cell.id)) continue;
    seen.add(cell.id);
    targets.push({ granularity, id: cell.id });
  }
  return targets;
}
//#endregion 📊️TableWindow
//#endregion 🔖️UiInterpreter
