/** 🎯 A logical cell selection carrying its exact table and underlying cell identity. */
export type TableCellPick = { readonly row: number; readonly column: number; readonly window: string; readonly table: string; readonly scope: string };

/** 📖 Parses the UTF-8 byte-length-framed selection without accepting noncanonical numbers. */
export function tableCellPickV1(id: string): TableCellPick | null {
  const match = /^table-cell:(0|[1-9]\d{0,9}):(0|[1-9]\d{0,9}):(0|[1-9]\d{0,9}):(0|[1-9]\d{0,9}):/u.exec(id);
  if (!match) return null;
  const row = Number(match[1]), column = Number(match[2]), windowLength = Number(match[3]), tableLength = Number(match[4]);
  if (row > 0xffffffff || column > 0xffffffff || windowLength === 0 || tableLength === 0 || windowLength > 0xffffffff || tableLength > 0xffffffff) return null;
  const body = id.slice(match[0].length);
  const bytes = new TextEncoder().encode(body);
  const tableEnd = windowLength + tableLength;
  if (tableEnd >= bytes.length) return null;
  try {
    const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
    const window = decoder.decode(bytes.subarray(0, windowLength));
    const table = decoder.decode(bytes.subarray(windowLength, tableEnd));
    const scope = decoder.decode(bytes.subarray(tableEnd));
    return window + table + scope === body && window.length > 0 && table.length > 0 && scope.length > 0 ? { row, column, window, table, scope } : null;
  } catch { return null; }
}

/** 🧭 Only the last pick in a domain can move its owning window. */
export function activeTableCellV1(ids: readonly string[], window: string) {
  const id = ids.at(-1);
  if (!id) return null;
  const target = tableCellPickV1(id);
  return target?.window === window ? { id, target } : null;
}
