import { expect, test } from "bun:test";
import rows from "./🔣️.json";
import { parseWorldPictureRequest, worldPictureSize } from "../🟦️.ts";

for (const row of rows) test("picture dimensions " + row.request.id, () => {
  const request = parseWorldPictureRequest({ pictureRequest: row.request });
  expect(request).not.toBeNull();
  expect(worldPictureSize(request!, row.view[0]!, row.view[1]!, 4096)).toEqual(row.expected);
});
test("invalid dimensions fall back to the view and large dimensions fit the device", () => {
  const invalid = parseWorldPictureRequest({ pictureRequest: { id: 1, width: 0 } })!;
  const large = parseWorldPictureRequest({ pictureRequest: { id: 2, width: 5000 } })!;
  expect(worldPictureSize(invalid, 800, 600, 4096)).toEqual([800, 600]);
  expect(worldPictureSize(large, 800, 600, 4096)).toEqual([4096, 3072]);
});
