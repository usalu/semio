/** 🧪️ Keyboard deletion selects an unambiguous enabled command from the guest menu. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import type { ContextMenuItemSpec } from "@semio-tech/framework";
import { boardDeleteMenuAction } from "../delete-menu.ts";
import fixture from "./delete-menu.json";

for (const row of fixture) test(row.name, () => {
  const items = row.items as readonly ContextMenuItemSpec[];
  assert.equal(boardDeleteMenuAction(items), row.selected === undefined ? undefined : items[row.selected]);
});
