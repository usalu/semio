import type { MeshStandardMaterial } from "@semio-tech/ui-react";

const opaque = new WeakSet<object>();

/** 🎭️ Records the glTF parser’s explicit or default OPAQUE alpha mode. */
export function markWorldOpaqueAlpha(material: object): void {
  opaque.add(material);
}

/** 🌫️ Keeps OPAQUE texture and factor alpha ignored while applying instance fade. */
export function preserveWorldOpaqueAlphaFade(source: object, material: MeshStandardMaterial, opacity: number): void {
  if (!opaque.has(source) || opacity >= 1) return;
  material.opacity = opacity;
  const compile = material.onBeforeCompile;
  const key = material.customProgramCacheKey();
  material.onBeforeCompile = function (shader, renderer) {
    compile.call(this, shader, renderer);
    shader.fragmentShader = shader.fragmentShader.replace("#include <opaque_fragment>", "diffuseColor.a = opacity;\n#include <opaque_fragment>");
  };
  material.customProgramCacheKey = () => `${key}|world-opaque-alpha-fade`;
  material.needsUpdate = true;
}
