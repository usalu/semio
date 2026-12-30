/** 🖼️ Owns shader materials for extended skinned geometry and follows live material replacements. */
import { MeshDepthMaterial, MeshDistanceMaterial, type Material, type Mesh } from "@semio-tech/ui-react";
import { createWorldSkinMaterial, type createWorldSkinTexture } from "../../🦵️gpu-skin/🟦️.ts";

/** 🎨️ Rebinds only on a material replacement and makes source changes visible before Three builds the render list. */
export function attachWorldSkinDraw(mesh: Mesh, skin: ReturnType<typeof createWorldSkinTexture>) {
  let original: Mesh["material"] | null = null;
  let installed: Mesh["material"] | null = null;
  let bindings: ReturnType<typeof createWorldSkinMaterial>[] = [];

  const disposeMaterials = () => {
    if (original && mesh.material === installed) mesh.material = original;
    for (const binding of bindings) binding.dispose();
    original = null;
    installed = null;
    bindings = [];
  };

  const shadow = (key: "customDepthMaterial" | "customDistanceMaterial", create: () => Material) => {
    let source: Material | undefined;
    let fallback: Material | undefined;
    let binding: ReturnType<typeof createWorldSkinMaterial> | undefined;
    const dispose = () => {
      if (binding && mesh[key] === binding.material) mesh[key] = source;
      binding?.dispose();
      fallback?.dispose();
      binding = undefined;
      fallback = undefined;
      source = undefined;
    };
    return {
      sync: (enabled: boolean) => {
        if (!enabled) return dispose();
        if (!binding || mesh[key] !== binding.material) {
          dispose();
          source = mesh[key];
          binding = createWorldSkinMaterial(source ?? (fallback = create()), skin);
          mesh[key] = binding.material;
        }
        binding.sync();
      },
      dispose,
    };
  };

  const depth = shadow("customDepthMaterial", () => new MeshDepthMaterial());
  const distance = shadow("customDistanceMaterial", () => new MeshDistanceMaterial());

  const sync = (shadows: boolean) => {
    if (mesh.material !== installed) {
      disposeMaterials();
      original = mesh.material;
      const materials = Array.isArray(original) ? original : [original];
      bindings = materials.map(material => createWorldSkinMaterial(material, skin));
      installed = Array.isArray(original) ? bindings.map(binding => binding.material) : bindings[0]!.material;
      mesh.material = installed;
    }
    for (const binding of bindings) binding.sync();
    depth.sync(shadows && mesh.castShadow);
    distance.sync(shadows && mesh.castShadow);
  };

  return {
    sync,
    dispose: () => {
      depth.dispose();
      distance.dispose();
      disposeMaterials();
    },
  };
}
