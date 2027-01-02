import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import type { ContextMenuItemSpec } from "@semio-tech/framework";
import type { BoardOutlineRow } from "../../🔬️board-parsing/🟦️.ts";
import { boardDeleteMenuAction } from "../../⌨️keyboard/delete-menu.ts";
import { boardOutlineDuplicateIds, boardOutlineRows, boardOutlineSelection, searchBoardOutlineRows } from "../../🌳️outline/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const rows = fixture.rows as readonly BoardOutlineRow[];
const menu = fixture.menu as readonly Readonly<{ items: readonly ContextMenuItemSpec[]; selected: string | null }>[];
const normalize = (value: string, locale: string) => value.toLocaleLowerCase(locale).normalize("NFD").replace(/\p{M}/gu, "");

test("Board routes only one explicitly authored selection deletion", () => {
  using db = new Database(":memory:");
  for (const { items, selected } of menu) {
    const rows = db.query(`SELECT json_extract(value, '$.id') AS id FROM json_each(?)
      WHERE json_extract(value, '$.intent')='delete'
        AND COALESCE(json_extract(value, '$.disabled'), 0)=0
        AND COALESCE(json_extract(value, '$.separator'), 0)=0
        AND COALESCE(json_array_length(value, '$.children'), 0)=0
        AND COALESCE(json_extract(value, '$.action'), '')<>''`).all(JSON.stringify(items)) as { id: string }[];
    expect(rows.length === 1 ? rows[0]!.id : null).toBe(selected);
    expect(boardDeleteMenuAction(items)?.id ?? null).toBe(selected);
  }
  expect(boardDeleteMenuAction(menu[0]!.items)?.args).toEqual({ target: "n-2" });
});

test("Board outline preserves accepted order, page, and membership", async () => {
  const { visible, duplicates, next, toggle } = fixture.outline;
  using db = new Database(":memory:");
  const filtered = db.query("SELECT json_extract(value, '$.id') AS id FROM json_each(?) WHERE json_extract(value, '$.granularity') IN ('node','handle') ORDER BY key").all(JSON.stringify(rows)) as { id: string }[];
  expect(filtered.map(row => row.id)).toEqual(visible);
  expect(boardOutlineRows(rows, { nodes: true, edges: false, handles: true }).map(row => row.id)).toEqual(visible);
  const duplicateIds = boardOutlineDuplicateIds(boardOutlineRows(rows, { nodes: true, edges: false, handles: true }));
  expect([...duplicateIds]).toEqual(duplicates);
  expect(await searchBoardOutlineRows(rows, "zahler", 2, "de", new AbortController().signal, normalize)).toEqual(next);
  expect(boardOutlineSelection(visible, "n-2", "invertive")).toEqual(toggle);
});

test("Board outline cancels between slices before publishing a match", async () => {
  const controller = new AbortController();
  const many = Array.from({ length: 150 }, (_, index): BoardOutlineRow => ({ id: String(index), granularity: "node", label: index === 149 ? "Match" : "Other" }));
  let yielded = 0;
  const found = await searchBoardOutlineRows(many, "match", 0, "en", controller.signal, normalize, 64, async () => {
    yielded++;
    controller.abort();
  });
  expect(yielded).toBe(1);
  expect(found).toBeNull();
});
