import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import { Mesh } from "three";
import { OBJLoader } from "three/addons/loaders/OBJLoader.js";
import fixture from "../../../../../../../✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🔣️recovered-identities.json";

test("the recovered import fixture contains a triangle", () => {
  const [mesh] = new OBJLoader().parse(fixture.model).children;
  expect(mesh).toBeInstanceOf(Mesh);
  expect((mesh as Mesh).geometry.getAttribute("position").count).toBe(3);
});

for (const prefix of [fixture.assetPrefix, fixture.cameraPrefix]) {
  test(`an appended ${prefix} ID must differ from every restored ID`, () => {
    const validate = new Ajv().compile({
      type: "array",
      items: { type: "string" },
      minItems: fixture.last - fixture.first + 2,
      uniqueItems: true,
    });
    const recovered = Array.from({ length: fixture.last - fixture.first + 1 }, (_, index) => prefix + (fixture.first + index));
    for (const id of recovered) expect(validate([...recovered, id])).toBe(false);
    expect(validate([...recovered, prefix + (fixture.last + 1)])).toBe(true);
  });
}

test("a later authoring admission never requires the deleted shot or camera to remain live", () => {
  const { document, rows } = fixture.shotAdmissions;
  const expected = new Set<string>();
  for (const row of rows) {
    for (const [prefix, key] of [["shot", "shot"], ["camera", "view"]] as const) {
      const input = [document, row.seed, key].map(part => `${Buffer.byteLength(part)}:${part}`).join("");
      const id = `${prefix}-${createHash("sha256").update(input).digest("hex").slice(0, 16)}`;
      expect(id).toBe(row[prefix]);
      expect(expected.has(id)).toBe(false);
      expected.add(id);
    }
  }
});
