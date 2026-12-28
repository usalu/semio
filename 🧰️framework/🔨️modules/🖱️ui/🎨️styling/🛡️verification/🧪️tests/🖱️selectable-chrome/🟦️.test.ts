import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import corpus from "../🧫️fixtures/🖱️selectable-chrome/🔣️.json";

const sheet = readFileSync(new URL("../../../🖌️ui/🎨️.css", import.meta.url), "utf8");
const rules = [...sheet.matchAll(/^ {4}(:is\(\[data-slot="panel"\][^\n]*) \{\n[^}]*?\n {6}user-select: (none|text);/gm)].map(([, selector, value]) => ({ selector: selector!, selectable: value === "text" }));

test("🖱️ panel chrome is not text selectable, fields and messages are", () => {
  expect(rules.map((rule) => rule.selectable)).toEqual([false, true]);
  for (const row of corpus) {
    let element: Element | null = new JSDOM(row.html).window.document.querySelector("[data-target]");
    let decided: boolean | undefined;
    for (; element && decided === undefined; element = element.parentElement) decided = rules.findLast((rule) => element!.matches(rule.selector))?.selectable;
    expect(decided ?? true, row.id).toBe(row.selectable);
  }
});
