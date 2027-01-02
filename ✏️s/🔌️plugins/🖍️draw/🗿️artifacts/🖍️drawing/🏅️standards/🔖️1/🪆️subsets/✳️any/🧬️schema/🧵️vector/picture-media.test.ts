import { expect, test } from "bun:test";
import { pictureMediaType } from "./🟦️.ts";
import fixture from "./picture-media.json";

test("vector media does not relabel an unknown picture as JPEG", () => {
  for (const row of fixture.cases) expect(pictureMediaType(row.input)).toBe(row.expected);
});
