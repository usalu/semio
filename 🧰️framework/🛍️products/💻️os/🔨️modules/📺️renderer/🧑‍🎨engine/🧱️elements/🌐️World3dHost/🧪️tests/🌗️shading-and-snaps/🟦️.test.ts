/** 🌗️ The shading words and the gumball snap steps, on the fixture the wgpu host's law reads too. */
import { expect, test } from "bun:test";
import { ShaderLib } from "three";
import { WORLD_FACE_ORIENTATION_COLORS, worldFaceOrientationShaderV1 } from "../../🎨️mesh-render/🧭️face-orientation/🟦️.ts";
import { gumballResolveDragSnaps, type GumballConfig } from "../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🎬️Scene/🧿️gumball-model/🟦️.ts";
import { worldShadingOpacityV1 } from "../../🔭️scene-schema/🟦️.ts";
import fixture from "../../🧫️fixtures/🌗️shading-and-snaps.json";

test("shading words", () => {
  for (const { word, opacity } of fixture.shading) expect(worldShadingOpacityV1(word)).toBe(opacity);
});

test("face orientation colours each side of three's unlit shader", () => {
  expect<Record<string, string>>({ ...WORLD_FACE_ORIENTATION_COLORS }).toEqual({ front: fixture.faceOrientation.front, back: fixture.faceOrientation.back });
  const shader = worldFaceOrientationShaderV1(ShaderLib.basic.fragmentShader);
  expect(shader).toContain("gl_FrontFacing ? diffuse : backColor");
  expect(shader.startsWith("uniform vec3 backColor;")).toBe(true);
});

test("gumball snap steps", () => {
  for (const { config, shift, expected } of fixture.snaps) {
    const { translationSnap, rotationSnap, scaleSnap } = gumballResolveDragSnaps(config as GumballConfig, shift);
    [translationSnap, rotationSnap, scaleSnap].forEach((step, at) => (expected[at] === null ? expect(step).toBeUndefined() : expect(step).toBeCloseTo(expected[at]!, 9)));
  }
});
