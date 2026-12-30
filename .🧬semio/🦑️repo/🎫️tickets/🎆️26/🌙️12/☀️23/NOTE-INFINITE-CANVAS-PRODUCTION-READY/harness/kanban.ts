/** 🗂️ The preview tree `note.kanban` sends, node for node as its Rust `preview` builds it. */
const button = (region: string, text: string | undefined, icon: string, label: string) => ({ key: region, type: "button", region, label, ...(text ? { text } : {}), icon });
const field = (region: string, value: string, placeholder: string, size: number, label: string, extra: object = {}) => ({ key: region, type: "field", region, label, value, placeholder, size, ...extra });
const column = (id: string, title: string, cards: readonly string[]) => ({
  key: `column:${id}`,
  type: "box",
  direction: "column",
  gap: 6,
  padding: 8,
  fill: { token: "muted" },
  radius: 8,
  scroll: true,
  grow: 1,
  region: `column:${id}`,
  label: `Column: ${title}`,
  children: [
    { key: `head:${id}`, type: "box", direction: "row", gap: 4, align: "center", children: [field(`columnTitle:${id}`, title, "Column", 13, `Rename column: ${title}`, { grow: 1 }), { key: `count:${id}`, type: "text", size: 12, color: { token: "muted-foreground" }, paragraphs: [{ runs: [{ text: String(cards.length) }] }] }, button(`removeColumn:${id}`, undefined, "trash-2", `Remove column: ${title}`)] },
    ...cards.map((body, index) => ({ key: `card:${id}-${index}`, type: "box", direction: "row", gap: 4, padding: 6, align: "center", fill: { token: "card" }, stroke: { token: "border" }, strokeWidth: 1, radius: 6, region: `card:${id}-${index}`, label: `Move card: ${body}`, children: [field(`cardText:${id}-${index}`, body, "Card", 12, `Edit card: ${body}`, { grow: 1 }), button(`removeCard:${id}-${index}`, undefined, "x", `Remove card: ${body}`)] })),
    button(`addCard:${id}`, "Card", "plus", `Add card: ${title}`),
  ],
});

export const kanbanPreview = {
  key: "kanban",
  type: "box",
  direction: "column",
  padding: 10,
  gap: 8,
  fill: { token: "background" },
  stroke: { token: "border" },
  strokeWidth: 1,
  radius: 10,
  children: [
    { key: "header", type: "box", direction: "row", gap: 4, align: "center", children: [field("title", "Sprint", "Board title", 15, "Edit title", { grow: 1 }), button("addColumn", "Column", "plus", "Add column")] },
    { key: "columns", type: "box", direction: "row", gap: 8, align: "stretch", scroll: true, grow: 1, region: "columns", label: "Columns", children: [column("todo", "To do", ["Write", "Draw"]), column("doing", "Doing", []), column("done", "Done", ["Plan"])] },
  ],
};
