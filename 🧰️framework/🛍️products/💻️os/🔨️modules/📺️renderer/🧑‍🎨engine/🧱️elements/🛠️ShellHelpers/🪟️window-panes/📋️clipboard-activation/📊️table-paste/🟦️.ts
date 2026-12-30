/** 📊 Reads a browser's table paste as tab-separated cells without attaching clipboard markup. */
type TableClipboard = { read(): Promise<readonly { types: readonly string[]; getType(type: string): Promise<Blob> }[]> };

const MAX_CELLS = 1_000_000;

function field(text: string): string {
  return /["\t\r\n]/.test(text) ? '"' + text.replaceAll('"', '""') + '"' : text;
}

export function htmlClipboardTableTextV1(html: string, document: Document): string | undefined {
  if (!html) return undefined;
  const template = document.createElement("template");
  template.innerHTML = html;
  const table = template.content.querySelector("table");
  if (!table?.rows.length) return undefined;
  for (const hidden of table.querySelectorAll("script,style,template,table")) hidden.remove();
  for (const br of table.querySelectorAll("br")) br.replaceWith("\n");
  const rows = Array.from(table.rows, () => [] as string[]);
  let remaining = MAX_CELLS;
  for (const [index, row] of Array.from(table.rows).entries()) {
    let column = 0;
    for (const cell of Array.from(row.cells)) {
      while (rows[index]![column] !== undefined) column++;
      const height = Math.min(cell.rowSpan || rows.length, rows.length - index);
      remaining -= height * cell.colSpan;
      if (remaining < 0 || column + cell.colSpan > MAX_CELLS) return undefined;
      for (let y = index; y < index + height; y++) {
        for (let x = column; x < column + cell.colSpan; x++) rows[y]![x] = "";
      }
      rows[index]![column] = field(cell.textContent ?? "");
      column += cell.colSpan;
    }
  }
  return rows.some(row => row.length) ? rows.map(row => row.join("\t")).join("\n") : undefined;
}

export async function htmlClipboardItemTextV1(clipboard: TableClipboard, document: Document): Promise<string | undefined> {
  for (const item of await clipboard.read()) {
    if (!item.types.includes("text/html")) continue;
    const table = htmlClipboardTableTextV1(await (await item.getType("text/html")).text(), document);
    if (table !== undefined) return table;
  }
  return undefined;
}
