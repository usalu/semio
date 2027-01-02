import { expect, test } from "bun:test";
import { MeshStandardMaterial } from "@semio-tech/ui-react";
import { markWorldOpaqueAlpha, preserveWorldOpaqueAlphaFade } from "../opaque-alpha.ts";

test("opaque GLTF ignores authored alpha while instance fades, preserving shader hooks", () => {
  const source = new MeshStandardMaterial({ opacity: 0.2 });
  markWorldOpaqueAlpha(source);
  const target = source.clone();
  target.opacity *= 0.5;
  target.onBeforeCompile = shader => { shader.fragmentShader = "prior\n" + shader.fragmentShader; };
  target.customProgramCacheKey = () => "prior";
  preserveWorldOpaqueAlphaFade(source, target, 0.5);
  const shader = { fragmentShader: "#include <alphamap_fragment>" } as Parameters<typeof target.onBeforeCompile>[0];
  target.onBeforeCompile(shader, {} as Parameters<typeof target.onBeforeCompile>[1]);
  expect(target.opacity).toBe(0.5);
  expect(shader.fragmentShader).toContain("prior\n#include <alphamap_fragment>\n diffuseColor.a = opacity;");
  expect(target.customProgramCacheKey()).toContain("prior");
  const other = new MeshStandardMaterial({ opacity: 0.2 });
  preserveWorldOpaqueAlphaFade(other, other, 0.5);
  expect(other.opacity).toBe(0.2);
});
