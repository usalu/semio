/** 🔮️ The match fixture re-decided by the JavaScript regular expression engine's Unicode matching. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";

const escaped = (query: string) => query.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");

test("matches agree with RegExp", () => {
  for (const row of fixture.matches as { text: string; query: string; matchCase?: boolean; wholeWord?: boolean; found: number[][] }[]) {
    const edge = "[\\p{L}\\p{N}\\p{M}_]";
    const source = row.wholeWord ? `(?<!${edge})${escaped(row.query)}(?!${edge})` : `${escaped(row.query)}(?!\\p{M})`;
    const found = [...row.text.matchAll(new RegExp(source, row.matchCase ? "gu" : "giu"))].map((match) => [[...row.text.slice(0, match.index)].length, [...match[0]].length]);
    expect(found).toEqual(row.found);
  }
});

test("replace all agrees with String.replaceAll", () => {
  for (const row of fixture.replaceAll) expect(row.content.replaceAll(row.query, row.replacement)).toBe(row.result);
});
