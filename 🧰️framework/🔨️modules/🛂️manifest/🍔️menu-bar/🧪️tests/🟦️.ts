/** 🍔️ Neutral menu-bar cases, shared with `🦀️.rs`; lodash groups the same entries as the reference. */
import { expect, test } from "bun:test";
import groupBy from "lodash/groupBy";
import uniqBy from "lodash/uniqBy";
import { MENU_BAR_LAYOUT_V1, menuBarV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("menus follow the neutral cases", () => {
  for (const item of fixture.cases) expect(menuBarV1(item.entries).map((menu) => ({ id: menu.id, ...menu.label, sections: menu.sections }))).toEqual(item.expected as never);
});

test("every section is lodash's group of its category", () => {
  for (const item of fixture.cases) {
    const groups = Object.values(groupBy(uniqBy(item.entries, "id"), "category")).map((group) => group.map((entry) => entry.id));
    const sections = menuBarV1(item.entries).flatMap((menu) => menu.sections);
    expect([...sections].sort()).toEqual([...groups].sort());
  }
});

test("a category belongs to one menu", () => {
  const categories = MENU_BAR_LAYOUT_V1.flatMap((menu) => menu.categories);
  expect(new Set(categories).size).toBe(categories.length);
});
