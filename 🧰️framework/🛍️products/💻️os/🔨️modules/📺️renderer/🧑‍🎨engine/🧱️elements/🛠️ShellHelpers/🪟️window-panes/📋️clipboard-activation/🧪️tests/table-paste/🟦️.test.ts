/** 📊 Checks both browser paste paths against the same table. */
import { expect, it, vi } from "vitest";
import { Blob } from "node:buffer";
import { tsvFormatRows } from "d3-dsv";
import { htmlClipboardItemTextV1, htmlClipboardTableTextV1 } from "../../📊️table-paste/🟦️.ts";
import cases from "./tables.json";

it.each(cases)("reads only the table in $html", async ({ html, rows }) => {
  const expected = rows ? tsvFormatRows(rows) : undefined;
  const getType = vi.fn(async () => new Blob([html], { type: "text/html" }));
  const read = async () => [{ types: ["text/html"], getType }];
  expect(htmlClipboardTableTextV1(html, document)).toBe(expected);
  expect(await htmlClipboardItemTextV1({ read }, document)).toBe(expected);
  expect(getType).toHaveBeenCalledWith("text/html");
});
