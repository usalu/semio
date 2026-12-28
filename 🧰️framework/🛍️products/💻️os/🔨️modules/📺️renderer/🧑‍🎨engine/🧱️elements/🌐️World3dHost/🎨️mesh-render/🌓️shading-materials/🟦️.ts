/** 🌓️ The materials a view shading paints every surface with: clay, normals, a UV checker, wireframe, and the wire drawn
 * over an authored material.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}; built once per renderer and shared by its
 * meshes, so switching shading uploads no geometry and one surface's section clip never reaches another.
 */
import { DataTexture, DoubleSide, MeshBasicMaterial, MeshNormalMaterial, MeshStandardMaterial, RepeatWrapping, SRGBColorSpace, type Material } from "@semio-tech/ui-react";

export type WorldShadingOverride = "clay" | "normals" | "uv" | "wireframe";

const HELD = new WeakMap<object, Map<string, Material>>();

const held = (owner: object, key: string, build: () => Material): Material => {
  let materials = HELD.get(owner);
  if (!materials) HELD.set(owner, (materials = new Map()));
  let material = materials.get(key);
  if (!material) materials.set(key, (material = build()));
  return material;
};

/** ♟️ An 8 by 8 checker whose colour drifts along u and v, so mirrored, stretched and overlapping UVs show. */
export function worldUvCheckerTexture(size = 8): DataTexture {
  const pixels = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y += 1) for (let x = 0; x < size; x += 1) {
    const light = (x + y) % 2 === 0 ? 1 : 0.55;
    pixels.set([Math.round(255 * light * (0.45 + (0.55 * x) / (size - 1))), Math.round(255 * light * (0.45 + (0.55 * y) / (size - 1))), Math.round(255 * light * 0.75), 255], (y * size + x) * 4);
  }
  const texture = new DataTexture(pixels, size, size);
  texture.colorSpace = SRGBColorSpace;
  texture.wrapS = texture.wrapT = RepeatWrapping;
  texture.needsUpdate = true;
  return texture;
}

export function worldShadingMaterial(owner: object, shading: WorldShadingOverride, flatShading = false): Material {
  return held(owner, `${shading}:${flatShading}`, () => {
    if (shading === "clay") return new MeshStandardMaterial({ color: "#b9b4ac", metalness: 0, roughness: 0.85, side: DoubleSide, flatShading });
    if (shading === "normals") return new MeshNormalMaterial({ side: DoubleSide, flatShading });
    if (shading === "uv") return new MeshBasicMaterial({ map: worldUvCheckerTexture(), side: DoubleSide });
    return new MeshBasicMaterial({ color: "#7d8590", wireframe: true, side: DoubleSide });
  });
}

/** 🕸️ The wire of the `overlay` shading. */
export function worldWireOverlayMaterial(owner: object): Material {
  return held(owner, "overlay", () => new MeshBasicMaterial({ color: "#14161a", wireframe: true, transparent: true, opacity: 0.55, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1 }));
}
