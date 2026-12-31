import { describe, expect, it } from "vitest";
import { ShaderLib } from "three";
import fixture from "./🔣️.json";
import { worldShadingMaterial, worldWireOverlayMaterial, type WorldShadingOverride } from "../🟦️.ts";

const modes = ["clay", "normals", "uv", "wireframe"] as const satisfies readonly WorldShadingOverride[];

describe("viewport shading", () => {
  it("keeps materials per renderer, mode and flatness", () => {
    const renderer = {};
    expect(modes).toEqual(fixture.modes);
    for (const mode of modes) {
      const material = worldShadingMaterial(renderer, mode, false);
      expect(worldShadingMaterial(renderer, mode, false)).toBe(material);
      expect(worldShadingMaterial(renderer, mode, true)).not.toBe(material);
      expect(worldShadingMaterial({}, mode, false)).not.toBe(material);
    }
    expect(worldShadingMaterial(renderer, "wireframe", false)).toHaveProperty("wireframe", true);
    expect(worldWireOverlayMaterial(renderer)).toHaveProperty("wireframe", true);
  });
  it("selects Three's normal and texture programs for the diagnostic views", () => {
    const owner = {};
    expect(worldShadingMaterial(owner, "normals", true)).toMatchObject({ type: fixture.diagnostics.normals, flatShading: true });
    expect(ShaderLib.normal.fragmentShader).toContain("#include <normal_fragment_begin>");
    const uv = worldShadingMaterial(owner, "uv", false);
    expect(uv.type).toBe(fixture.diagnostics.uv);
    expect(ShaderLib.basic.fragmentShader).toContain("#include <map_fragment>");
    const { width, height, samples } = fixture.diagnostics.checker;
    expect(uv).toHaveProperty("map.image.width", width);
    expect(uv).toHaveProperty("map.image.height", height);
    for (const { x, y, rgba } of samples) {
      const offset = (y * width + x) * 4;
      rgba.forEach((value, channel) => expect(uv).toHaveProperty(`map.image.data.${offset + channel}`, value));
    }
  });
});
