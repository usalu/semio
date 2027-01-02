"""🧩️ Prepare the missing World3d section modules against the shared renderer contracts."""
from pathlib import Path
import sys

modelling = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📏️modelling/🟦️.tsx").parent
world = modelling.parent
files = {
    modelling / "section-source-stencil.ts": '''import { InstancedMesh, Mesh, type MeshBasicMaterial } from "@semio-tech/ui-react";

/** 🔁️ Keeps the stencil pass on the source's active instances and shared transform buffer. */
export function syncWorld3dSectionStencilPass(solid: Mesh, pass: Mesh): void {
  if (!(solid as InstancedMesh).isInstancedMesh || !(pass as InstancedMesh).isInstancedMesh) return;
  const source = solid as InstancedMesh;
  const stencil = pass as InstancedMesh;
  stencil.instanceMatrix = source.instanceMatrix;
  stencil.count = source.count;
}

/** ✂️ Creates one stencil pass as a child of the source solid without duplicating geometry or instance storage. */
export function world3dSectionStencilPass(solid: Mesh, material: MeshBasicMaterial): Mesh {
  if (!(solid as InstancedMesh).isInstancedMesh) return new Mesh(solid.geometry, material);
  const pass = new InstancedMesh(solid.geometry, material, 0);
  pass.frustumCulled = false;
  syncWorld3dSectionStencilPass(solid, pass);
  pass.onBeforeRender = () => syncWorld3dSectionStencilPass(solid, pass);
  return pass;
}
''',
    modelling / "section-uniform-opacity.ts": '''import type { Mesh } from "@semio-tech/ui-react";

/** 🌫️ Reports a common scalar opacity only for visible sections with spatially uniform coverage. */
export function world3dUniformSectionOpacity(solids: readonly Mesh[]): number | null {
  let opacity: number | null = null;
  for (const solid of solids) {
    const materials = Array.isArray(solid.material) ? solid.material : [solid.material];
    for (const material of materials) {
      if (!material.visible) continue;
      if (material.alphaTest > 0 || material.alphaHash || ("transmission" in material && typeof material.transmission === "number" && material.transmission > 0)) return null;
      if (material.transparent && (("map" in material && material.map) || ("alphaMap" in material && material.alphaMap) || (material.vertexColors && solid.geometry.getAttribute("color")?.itemSize === 4))) return null;
      const value = material.transparent ? material.opacity : 1;
      if (!Number.isFinite(value) || value < 0 || value > 1 || (opacity !== null && opacity !== value)) return null;
      opacity = value;
    }
  }
  return opacity;
}
''',
    world / "🧪️tests/🧩️component/section-instances.json": '''{
  "box": [2, 4, 6],
  "parent": [3, 5, 1],
  "instances": [[0, 0, 0], [6, 2, 6], [12, 4, 0]],
  "count": 2,
  "plane": { "normal": [0, 0, 1], "constant": -2 }
}
''',
}

for path, candidate in files.items():
    if path.exists():
        print(f"Existing shared source kept: {path.name}")
        continue
    target = path if "--install" in sys.argv else Path(__file__).parent / "🗑️generated" / path.name
    with target.open("x" if "--install" in sys.argv else "w") as file:
        file.write(candidate)
    print(f"Prepared {target.name}")
