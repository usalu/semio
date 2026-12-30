import { describe, expect, it } from "vitest";
import { DoubleSide, MeshPhysicalMaterial } from "three";
import fixture from "./🔣️.json";
import { worldSurfaceMaterial, worldTextureSet, WORLD_TEXTURE_ROLES } from "../🟦️.ts";

describe("authored surface material", () => {
  it("maps the authored physical values and glTF texture roles", () => {
    const material = worldSurfaceMaterial("sample", fixture.input, false) as MeshPhysicalMaterial;
    expect(material).toBeInstanceOf(MeshPhysicalMaterial);
    expect(material.color.toArray()).toEqual(fixture.expected.color);
    expect(material.opacity).toBe(fixture.expected.opacity);
    expect(material.metalness).toBe(fixture.expected.metalness);
    expect(material.roughness).toBe(fixture.expected.roughness);
    expect(material.normalScale.toArray()).toEqual(fixture.expected.normalScale);
    expect(material.aoMapIntensity).toBe(fixture.expected.aoMapIntensity);
    expect(material.side).toBe(DoubleSide);
    expect(material.transparent).toBe(true);
    expect(WORLD_TEXTURE_ROLES.metallicRoughnessTexture[0]).toEqual(["metalnessMap", "roughnessMap"]);
    expect(worldTextureSet({ normalTexture: 2 }, "normalTexture")).toBe(2);
  });
});
