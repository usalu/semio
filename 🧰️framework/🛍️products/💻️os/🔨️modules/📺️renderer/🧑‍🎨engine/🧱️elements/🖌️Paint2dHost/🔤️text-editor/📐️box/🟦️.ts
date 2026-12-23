/** 📐️ The size and anchoring of a visible on-canvas text field, in the field's local CSS pixels. */

export type TextEditorBox = { readonly rows: number; readonly columns: number; readonly width: number | null; readonly shift: number };

const SHIFT = { start: 0, center: 0.5, end: 1 } as const;
const MINIMUM_COLUMNS = 8;

/** 🧾️ `rows` and `columns` fit the typed lines; `shift` is the share of the width that lies before the anchor when the text has no box. */
export function textEditorBox(value: string, align: keyof typeof SHIFT, width?: number): TextEditorBox {
  const lines = value.split("\n");
  const columns = Math.max(MINIMUM_COLUMNS, ...lines.map(line => [...line].length + 1));
  return { rows: lines.length, columns, width: width ?? null, shift: width === undefined ? SHIFT[align] : 0 };
}
