/** 🧭️ The face-orientation display: front faces in one colour, back faces in another, unlit — the wgpu world shader's policy bit 64. */
import { Color, DoubleSide, MeshBasicMaterial } from "@semio-tech/ui-react";
import { WORLD_SURFACE_DEPTH_OFFSET } from "../🪟️surface-look/🟦️.ts";

export const WORLD_FACE_ORIENTATION_COLORS = { front: "#3f6fd1", back: "#d13f3f" } as const;

const DIFFUSE = "vec4 diffuseColor = vec4( diffuse, opacity );";

/** ✂️ Rewrites the unlit fragment shader so the visible side of a face picks its colour. */
export function worldFaceOrientationShaderV1(fragmentShader: string): string {
  return `uniform vec3 backColor;\n${fragmentShader.replace(DIFFUSE, "vec4 diffuseColor = vec4( gl_FrontFacing ? diffuse : backColor, opacity );")}`;
}

export function worldFaceOrientationMaterialV1(): MeshBasicMaterial {
  const material = new MeshBasicMaterial({ ...WORLD_SURFACE_DEPTH_OFFSET, color: WORLD_FACE_ORIENTATION_COLORS.front, side: DoubleSide, toneMapped: false });
  material.onBeforeCompile = (shader) => {
    shader.uniforms.backColor = { value: new Color(WORLD_FACE_ORIENTATION_COLORS.back) };
    shader.fragmentShader = worldFaceOrientationShaderV1(shader.fragmentShader);
  };
  material.customProgramCacheKey = () => "world-face-orientation";
  return material;
}
