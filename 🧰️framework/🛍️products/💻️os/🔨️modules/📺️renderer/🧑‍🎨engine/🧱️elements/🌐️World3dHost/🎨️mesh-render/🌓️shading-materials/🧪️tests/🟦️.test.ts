import { describe, expect, it } from "vitest";
import { ShaderLib } from "three";
import fixture from "./🔣️.json";
import { worldShadingMaterial, worldWireOverlayMaterial } from "../🟦️.ts";

describe("viewport shading", () => {
  it("keeps materials per renderer, mode and flatness", () => {
    const renderer = {};
    for (const mode of fixture.modes) {
      const material = worldShadingMaterial(renderer, mode, false);
      expect(worldShadingMaterial(renderer, mode, false)).toBe(material);
      expect(worldShadingMaterial(renderer, mode, true)).not.toBe(material);
      expect(worldShadingMaterial({}, mode, false)).not.toBe(material);
    }
    expect(worldShadingMaterial(renderer, "wireframe", false).wireframe).toBe(true);
    expect(worldWireOverlayMaterial(renderer).wireframe).toBe(true);
  });
  it("injects the diagnostic programs into the Three standard shader", () => {
    for (const mode of ["normals", "uv"]) {
      const material = worldShadingMaterial({}, mode, false);
      const shader = { ...ShaderLib.standard, uniforms: {} };
      material.onBeforeCompile(shader as never, {} as never);
      expect(shader.fragmentShader).toContain(mode === "uv" ? "worldDebugUv" : "normalize( normal )");
    }
  });
});
