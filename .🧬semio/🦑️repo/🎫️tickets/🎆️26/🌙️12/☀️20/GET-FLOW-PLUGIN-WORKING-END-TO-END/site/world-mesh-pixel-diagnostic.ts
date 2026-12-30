import { geometryFromMesh } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { AmbientLight, Color, Mesh, MeshStandardMaterial, OrthographicCamera, Scene, WebGLRenderer, WebGLRenderTarget } from "three";

/** 🔺️ Compare a real World3D mesh geometry against the same empty render target. */
export function inspectWorldMeshPixels(): { inside: number; outside: number } {
  const renderer = new WebGLRenderer({ antialias: false });
  const target = new WebGLRenderTarget(128, 128);
  const scene = new Scene(); scene.background = new Color(0x101010);
  const camera = new OrthographicCamera(-2, 2, 2, -2, 0.1, 10); camera.position.set(0, 0, 5); camera.lookAt(0, 0, 0); camera.updateMatrixWorld();
  scene.add(new AmbientLight(0xffffff, 1));
  const geometry = geometryFromMesh({ positions: [-1, -1, 0, 1, -1, 0, 0, 1, 0], indices: [0, 1, 2] });
  const material = new MeshStandardMaterial({ color: 0xe02010, roughness: 1, metalness: 0 });
  const mesh = new Mesh(geometry, material);
  const before = new Uint8Array(128 * 128 * 4), after = new Uint8Array(before.length);
  try {
    renderer.setRenderTarget(target); renderer.render(scene, camera); renderer.readRenderTargetPixels(target, 0, 0, 128, 128, before);
    scene.add(mesh); renderer.render(scene, camera); renderer.readRenderTargetPixels(target, 0, 0, 128, 128, after);
    let inside = 0, outside = 0;
    for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) {
      const at = (y * 128 + x) * 4;
      if (!after.subarray(at, at + 4).some((value, i) => value !== before[at + i])) continue;
      if (x >= 32 && x < 96 && y >= 32 && y < 96) inside++; else outside++;
    }
    if (inside < 500 || outside !== 0) throw new Error(`mesh difference: inside=${inside}, outside=${outside}`);
    return { inside, outside };
  } finally { geometry.dispose(); material.dispose(); target.dispose(); renderer.dispose(); }
}
