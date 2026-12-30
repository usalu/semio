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

test.each(fixture.replacements)("replacement: $name", ({ first, second, picture }) => {
  const withdrawFirst = offerDrawnPictureV1("9", "sheet", first);
  const withdrawSecond = offerDrawnPictureV1("9", "sheet", second);
  withdrawFirst();
  const seen = drawnPictureV1("9");
  expect(seen instanceof Uint8Array ? [...seen] : seen).toEqual(picture);
  withdrawSecond();
  expect(drawnPictureV1("9")).toBeNull();
});
