import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./🔣️.json";
import { createWorldSceneImagesV1, worldSceneImageRecordsV1 } from "../🟦️.ts";

test("encodes only valid image records and agrees with a DOM data URL", () => {
  const images = worldSceneImageRecordsV1(cases);
  const dom = new JSDOM();
  for (const row of cases) {
    expect(images.get(row.id) ?? null).toBe(row.expected);
    if (row.expected) { const image = dom.window.document.createElement("img"); image.src = images.get(row.id)!; expect(image.src).toBe(row.expected); }
  }
  dom.window.close();
});

test("resolves per window, rejects conflicting IDs and releases each publication", () => {
  const first = createWorldSceneImagesV1(), second = createWorldSceneImagesV1();
  const a = {}, b = {};
  const initial = worldSceneImageRecordsV1([cases[0]!]);
  const other = worldSceneImageRecordsV1([{ id: "image-0", image: { mime: "image/png", base64: "BAUG" } }]);
  let changes = 0;
  const unsubscribe = first.subscribe(() => changes++);
  first.publish(a, initial);
  expect(first.resolve("image-0")).toBe("data:image/png;base64,AQID");
  expect(second.resolve("image-0")).toBe("image-0");
  expect(first.resolve("https://example.test/a.png")).toBe("https://example.test/a.png");
  first.publish(b, other);
  expect(first.resolve("image-0")).toBe("image-0");
  first.remove(b);
  expect(first.resolve("image-0")).toBe("data:image/png;base64,AQID");
  first.remove(a);
  expect(first.resolve("image-0")).toBe("image-0");
  expect(changes).toBe(4);
  first.retire();
  first.publish(a, initial);
  expect(first.resolve("image-0")).toBe("image-0");
  expect(changes).toBe(4);
  unsubscribe();
});

test("a conflicting duplicate in one scene cannot resolve", () => {
  const records = worldSceneImageRecordsV1([{id:"image-0",image:{mime:"image/png",base64:"AQID"}},{id:"image-0",image:{mime:"image/png",base64:"BAUG"}},{id:"image-0",image:{mime:"image/png",base64:"AQID"}}]);
  expect(records.get("image-0")).toBeNull();
});
