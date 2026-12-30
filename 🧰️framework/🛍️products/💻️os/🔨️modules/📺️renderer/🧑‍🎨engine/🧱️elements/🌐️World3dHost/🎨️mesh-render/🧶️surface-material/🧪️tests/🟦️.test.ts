import { describe, expect, it } from "vitest";
import { DoubleSide, type MeshPhysicalMaterial } from "three";
import fixture from "./🔣️.json";
import { worldSurfaceMaterial, worldTextureSet, WORLD_TEXTURE_ROLES } from "../🟦️.ts";

describe("authored surface material", () => {
  it("maps core glTF values and texture roles through the standard material", () => {
    const material = worldSurfaceMaterial("sample", fixture.input, false);
    expect(material.type).toBe("MeshStandardMaterial");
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
    material.dispose();
  });

  it("uses the physical shader when authored extension properties require it", () => {
    const { input, expected } = fixture.physicalExtension;
    const material = worldSurfaceMaterial("sample", { ...fixture.input, ...input }, false) as MeshPhysicalMaterial;
    expect(material.type).toBe("MeshPhysicalMaterial");
    expect(material.clearcoat).toBe(expected.clearcoat);
    expect(material.clearcoatRoughness).toBe(expected.clearcoatRoughness);
    expect(material.ior).toBe(expected.ior);
    expect(material.color.toArray()).toEqual(fixture.expected.color);
    material.dispose();
  });
});
