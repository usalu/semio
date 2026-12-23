import { expect, test } from "bun:test";
import { argumentOptionsAnswer, argumentOptionsSource, preselectedOptions, searchedOptions } from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

test("a search keeps matching and picked rows", () => {
  for (const row of fixture.search) expect(searchedOptions(fixture.rows, row.query, row.picked).map((option) => option.id)).toEqual(row.shown);
});

test("the selection preselects listed rows", () => {
  for (const row of fixture.selection) expect([...preselectedOptions(fixture.rows, row.selected, row.many)]).toEqual(row.picks);
});

test("only a page of id and name rows is an answer", () => {
  for (const row of fixture.answers) expect(argumentOptionsAnswer(new TextEncoder().encode(row.text)) ?? null).toEqual(row.page);
});

test("a list collects its pages and fails when one is missing", async () => {
  for (const row of fixture.paging) {
    let page = 0;
    const source = argumentOptionsSource(async () => (page < row.pages.length ? new TextEncoder().encode(row.pages[page++]) : undefined), "en");
    expect((await source(["wall"], new AbortController().signal))?.map((option) => option.id) ?? null).toEqual(row.ids);
  }
});
