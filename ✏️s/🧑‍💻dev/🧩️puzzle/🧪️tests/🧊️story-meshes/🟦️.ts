import { describe, expect, it } from "bun:test";
import { puzzleStoryMeshesV1 } from "../../📖️stories/🧊️meshes/🟦️.ts";
import fixture from "../🧫️fixtures/🧊️story-meshes/🔣️.json";

const catalog: Record<string, string> = fixture.catalog;
const resolve = (url: string | undefined): string | null => (url !== undefined ? catalog[url] ?? null : null);

describe("🧊️ puzzle story meshes", () => {
  const result = puzzleStoryMeshesV1(fixture.items, resolve);

  it("declares one mesh per distinct resolved url and one neutral mesh", () => { expect(result.meshes).toEqual(fixture.meshes); });
  it("points every item at its mesh and the unresolved ones at the neutral mesh", () => { expect(fixture.items.map((item) => result.meshIdOf(item.id))).toEqual(fixture.meshIds); });
  it("lists the unresolved mesh identities once", () => { expect(result.unresolved).toEqual(fixture.unresolved); });
  it("declares no neutral mesh when every item resolves", () => { expect(puzzleStoryMeshesV1([fixture.items[0]!], resolve).meshes).toEqual(fixture.allResolvedMeshes); });
});
