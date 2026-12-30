import { expect, test } from "bun:test";
import rows from "./🔣️.json";
import { worldPictureSizeV1 } from "../🟦️.tsx";

for (const row of rows) test("picture dimensions " + row.request.id, () => {
  expect(worldPictureSizeV1(row.request, row.view[0]!, row.view[1]!, 4096)).toEqual(row.expected);
});
test("rejects invalid and excessive dimensions", () => {
  expect(() => worldPictureSizeV1({ id: 1, width: 0 }, 800, 600, 4096)).toThrow();
  expect(() => worldPictureSizeV1({ id: 1, width: 5000 }, 800, 600, 4096)).toThrow();
});
