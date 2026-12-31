import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./🔣️.json";
import ambiguity from "./ambiguity.json";
import { LocalDocumentOwnerRegistryV1 } from "../../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import ownersFixture from "./owners.json";
import { createWorldSceneImages, worldSceneImageRecords } from "../🟦️.ts";

const registry = new LocalDocumentOwnerRegistryV1();
const owner = registry.acquire(ownersFixture.first);

test("only valid pictures resolve and their bytes agree with the DOM decoder", () => {
  const dom = new JSDOM();
  const images = createWorldSceneImages((bytes, mime) => `data:${mime};base64,${Buffer.from(bytes).toString("base64")}`, () => {});
  const release = images.publish(owner, worldSceneImageRecords(cases));
  for (const row of cases) {
    const source = images.url(owner, row.id);
    expect(source ?? null).toBe(row.expected);
    if (source) { const image = dom.window.document.createElement("img"); image.src = source; expect(image.src).toBe(row.expected); }
  }
  release();
  dom.window.close();
});

for (const row of ambiguity) test(row.id, () => {
  const images = createWorldSceneImages(() => "object-url", () => {});
  const release = images.publish(owner, worldSceneImageRecords(row.images.map((image) => ({ id: "image-0", image }))));
  expect(images.url(owner, "image-0") === "object-url").toBe(row.resolved);
  release();
});

test("equal bytes with different media types are ambiguous across surfaces", () => {
  const freed: string[] = [];
  const images = createWorldSceneImages(() => "object-url", (url) => freed.push(url));
  const first = images.publish(owner, worldSceneImageRecords([{ id: "image-0", image: { mime: "image/png", base64: "AQID" } }]));
  expect(images.url(owner, "image-0")).toBe("object-url");
  const second = images.publish(owner, worldSceneImageRecords([{ id: "image-0", image: { mime: "image/jpeg", base64: "AQID" } }]));
  expect(images.url(owner, "image-0")).toBeUndefined();
  expect(freed).toEqual(["object-url"]);
  second(); first();
});


test("document owners isolate pictures and retire their URLs", () => {
  const owners = new LocalDocumentOwnerRegistryV1();
  const first = owners.acquire(ownersFixture.first), same = owners.acquire(ownersFixture.first), second = owners.acquire(ownersFixture.second);
  expect(same).toBe(first);
  const twin = new LocalDocumentOwnerRegistryV1().acquire(ownersFixture.first);
  expect(twin.id).toBe(first.id); expect(twin).not.toBe(first);
  const freed: string[] = [], changes: string[] = [];
  let next = 0;
  const images = createWorldSceneImages((bytes, mime) => mime + ":" + [...bytes].join(",") + ":" + ++next, url => freed.push(url));
  const read = (owner: typeof first) => images.url(owner, "image-0");
  const one = worldSceneImageRecords([{ id: "image-0", image: ownersFixture.imageA }]);
  const other = worldSceneImageRecords([{ id: "image-0", image: ownersFixture.imageB }]);
  const unsub = images.subscribe(first, () => changes.push("first"));
  const a = images.publish(first, one), shared = images.publish(same, one), b = images.publish(second, other);
  expect(read(twin)).toBeUndefined();
  const aUrl = read(first), bUrl = read(second);
  expect(aUrl).not.toBe(bUrl);
  a(); expect(read(first)).toBe(aUrl);
  const conflict = images.publish(first, other);
  expect(read(first)).toBeUndefined(); expect(read(second)).toBe(bUrl); expect(freed).toEqual([aUrl!]);
  conflict(); const fresh = read(first); expect(fresh).toBeDefined(); expect(fresh).not.toBe(aUrl);
  owners.retire(ownersFixture.first);
  expect(read(first)).toBeUndefined(); expect(read(second)).toBe(bUrl); expect(freed).toEqual([aUrl!, fresh!]);
  expect(changes.length).toBeGreaterThan(0);
  const late = images.publish(first, one); expect(read(first)).toBeUndefined();
  const renewed = owners.acquire(ownersFixture.first); expect(renewed).not.toBe(first); expect(read(renewed)).toBeUndefined();
  shared(); late(); unsub(); b(); expect(freed).toEqual([aUrl!, fresh!, bUrl!]);
});
