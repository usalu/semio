/** 🖼 Reads a live workbook cell at a browser animation frame, even when its row has remounted. */
export function readSpeedCellPaintV1({ sheet, row, column, wanted }: Readonly<{
  sheet: string; row: number; column: number; wanted: string;
}>): number | false {
  const selector = `[role="grid"][aria-label="${CSS.escape(sheet)}"] [data-table-row-index="${row}"] [role="gridcell"][data-table-column-index="${column}"]`;
  const cell = Array.from(document.querySelectorAll<HTMLElement>(selector)).find(node =>
    node.getClientRects().length > 0 && !node.closest('[aria-hidden="true"], [inert]'));
  if (!cell) return false;
  const input = cell.querySelector("input");
  if (input) return input.value.trim() === wanted && performance.now();
  const copy = cell.cloneNode(true) as Element;
  for (const extra of copy.querySelectorAll('.sr-only, button, [data-table-icon], [role="note"], [role="listbox"]')) extra.remove();
  return (copy.textContent ?? "").trim() === wanted && performance.now();
}
