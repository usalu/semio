/** 🪟️ Scene pictures by name: one URL per picture, none when surfaces disagree, freed with the last holder. */
import { expect, test } from "bun:test";
import { createWorldSceneImages } from "../../🎨️mesh-render/🪟️scene-images/🟦️.ts";
import { LocalDocumentOwnerRegistryV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";

test("a name resolves once, is withheld when ambiguous and released at the end", () => {
  const made: number[] = [];
  const freed: string[] = [];
  const images = createWorldSceneImages((bytes) => `url:${made.push(bytes.length)}`, (url) => freed.push(url));
  const owner = new LocalDocumentOwnerRegistryV1().acquire({
    pluginId: "stdio-gltf", appId: "editor", sessionInstanceId: 1, runtimeKey: "page", clientInstanceId: "browser",
  });
  const picture = { mime: "image/jpeg", base64: "AAAA" };
  const first = images.publish(owner, new Map([["image-0", picture]]));
  const second = images.publish(owner, new Map([["image-0", picture]]));
  expect([images.url(owner, "image-0"), images.url(owner, "image-0"), images.url(owner, "image-1"), made]).toEqual(["url:1", "url:1", undefined, [3]]);
  const other = images.publish(owner, new Map([["image-0", { ...picture, base64: "AQID" }]]));
  expect([images.url(owner, "image-0"), freed]).toEqual([undefined, ["url:1"]]);
  other();
  expect(images.url(owner, "image-0")).toBe("url:2");
  first();
  second();
  expect([images.url(owner, "image-0"), freed]).toEqual([undefined, ["url:1", "url:2"]]);
});
