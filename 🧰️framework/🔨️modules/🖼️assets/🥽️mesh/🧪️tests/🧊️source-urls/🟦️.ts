import { describe, expect, it } from "bun:test";
import { parseMeshDeliveryCatalog } from "../../🟦️.ts";
import { meshSourceUrlV1 } from "../../🧊️source-urls/🟦️.ts";

const catalog = parseMeshDeliveryCatalog({
  $schema: "s",
  version: 1,
  collections: [{ catalog: "c.json", root: "x", output: "o" }],
  entries: [],
}, () => ({ $schema: "s", version: 1, entries: [{ url: "/mesh/🧊️a.glb", path: "a.glb" }, { url: "/mesh/🧊️b.glb", path: "b.glb" }] }));
const urls = { "x/a.glb": "/assets/a-hash.glb" };

describe("🧊️ story mesh source urls", () => {
  it("maps a public mesh identity through the catalog to the emitted source url", () => { expect(meshSourceUrlV1("/mesh/🧊️a.glb", catalog, urls)).toBe("/assets/a-hash.glb"); });
  it("is null for an identity the catalog does not name", () => { expect(meshSourceUrlV1("/mesh/🧊️missing.glb", catalog, urls)).toBeNull(); });
  it("is null for a catalog identity whose source file was not emitted", () => { expect(meshSourceUrlV1("/mesh/🧊️b.glb", catalog, urls)).toBeNull(); });
  it("passes a non-mesh url through and refuses an empty one", () => {
    expect(meshSourceUrlV1("https://owner.test/x.glb", catalog, urls)).toBe("https://owner.test/x.glb");
    expect(meshSourceUrlV1("", catalog, urls)).toBeNull();
    expect(meshSourceUrlV1(undefined, catalog, urls)).toBeNull();
  });
});
