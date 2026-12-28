/** 🪟️ Scene pictures by name: one URL per picture, none when surfaces disagree, freed with the last holder. */
import { expect, test } from "bun:test";
import { createWorldSceneImages } from "../../🎨️mesh-render/🪟️scene-images/🟦️.ts";

test("a name resolves once, is withheld when ambiguous and released at the end", () => {
  const made: number[] = [];
  const freed: string[] = [];
  const images = createWorldSceneImages((bytes) => `url:${made.push(bytes.length)}`, (url) => freed.push(url));
  const picture = { mime: "image/jpeg", base64: "AAAA", key: "a" };
  const first = images.publish(new Map([["image-0", picture]]));
  const second = images.publish(new Map([["image-0", picture]]));
  expect([images.url("image-0"), images.url("image-0"), images.url("image-1"), made]).toEqual(["url:1", "url:1", undefined, [3]]);
  const other = images.publish(new Map([["image-0", { ...picture, key: "b" }]]));
  expect([images.url("image-0"), freed]).toEqual([undefined, ["url:1"]]);
  other();
  expect(images.url("image-0")).toBe("url:2");
  first();
  second();
  expect([images.url("image-0"), freed]).toEqual([undefined, ["url:1", "url:2"]]);
});
