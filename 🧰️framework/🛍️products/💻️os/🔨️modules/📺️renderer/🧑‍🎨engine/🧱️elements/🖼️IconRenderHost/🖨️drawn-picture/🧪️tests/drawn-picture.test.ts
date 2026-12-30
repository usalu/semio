import { expect, test } from "bun:test";
import { dataUrlBytesV1, drawnPictureV1, offerDrawnPictureV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

test.each(fixture.bytes)("bytes: $name", async ({ url, bytes }) => {
  expect([...dataUrlBytesV1(url)]).toEqual(bytes);
  expect([...new Uint8Array(await (await fetch(url)).arrayBuffer())]).toEqual(bytes);
});

test.each(fixture.offers)("offer: $name", ({ surfaces, picture }) => {
  const withdrawals = Object.entries(surfaces).map(([surface, url]) => offerDrawnPictureV1("7", surface, url));
  const seen = drawnPictureV1("7");
  expect(seen instanceof Uint8Array ? [...seen] : seen).toEqual(picture);
  expect(drawnPictureV1("8")).toBeNull();
  withdrawals.forEach((withdraw) => withdraw());
  expect(drawnPictureV1("7")).toBeNull();
});

test("a replaced offer outlives the withdrawal of the old one", () => {
  const first = offerDrawnPictureV1("9", "sheet", null), second = offerDrawnPictureV1("9", "sheet", "data:text/plain,C");
  first();
  expect(drawnPictureV1("9")).toEqual(new Uint8Array([67]));
  second();
  expect(drawnPictureV1("9")).toBeNull();
});
