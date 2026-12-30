import { expect, test } from "bun:test";
import cases from "./🔣️.json";

test("the page counts follow from slicing the same bytes with a Blob", async () => {
  for (const { id, size, maximum, pages } of cases) {
    const text = Uint8Array.from({ length: size }, (_, index) => index % 251);
    const blob = new Blob([text]);
    const parts: Blob[] = [];
    for (let start = 0; start < blob.size; start += 4096) parts.push(blob.slice(start, start + 4096));
    if (pages !== undefined) expect([id, parts.length]).toEqual([id, pages]);
    expect(new Uint8Array(await new Blob(parts).arrayBuffer())).toEqual(text);
    if (size > maximum) expect(pages).toBeUndefined();
  }
});
