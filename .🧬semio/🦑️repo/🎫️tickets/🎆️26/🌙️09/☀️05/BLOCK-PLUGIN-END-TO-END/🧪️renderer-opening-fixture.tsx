import * as React from "react";
import { createRoot } from "react-dom/client";
import { Canvas } from "@react-three/fiber";
import { AmbientLight, Color, DirectionalLight, HemisphereLight, PerspectiveCamera, Scene, WebGLRenderer, Box3, Vector3, NoToneMapping } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { cloneWorldGlbSurface, GlbInstanceMesh, openWorldGlbSource, resetWorldGlbCache, retainWorldGlbSource, worldGlbProgress, worldGlbSourceCanCancel } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧩️glb-surface/🟦️.tsx";
import { lightWorldMetalsV1, worldMetalMaterialsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧩️glb-surface/🎨️material/🟦️.ts";
import { world3dLightRigV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/☀️lighting/🟦️.ts";
import { createWorldMeshLoading } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🟦️.ts";
import { WorldMeshAsset, WorldMeshLoadingContext, WorldMeshLoadingPane } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🟦️.tsx";
import { useWorldMeshOpeningV1, WorldMeshOpeningHandoverV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🛫️opening/🟦️.ts";

async function shade(url: string, meshColor: string, background: string, fixed: boolean) {
  const gltf = await new GLTFLoader().loadAsync(url);
  const object = fixed ? cloneWorldGlbSurface(gltf.scene, "neutral", { meshColor, emissiveIntensity: 0, opacity: 1 }) : gltf.scene;
  const renderer = new WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  renderer.setSize(480, 320);
  renderer.toneMapping = NoToneMapping;
  const scene = new Scene();
  scene.background = new Color(background);
  scene.add(object);
  const rig = world3dLightRigV1(undefined);
  scene.add(new AmbientLight(rig.ambient.color, rig.ambient.intensity));
  const hemisphere = new HemisphereLight(rig.hemisphere.sky, rig.hemisphere.ground, rig.hemisphere.intensity);
  hemisphere.position.set(0, 0, 1);
  scene.add(hemisphere);
  for (const light of [rig.key!, ...rig.fills]) {
    const directional = new DirectionalLight(light.color, light.intensity);
    directional.position.set(...light.direction);
    scene.add(directional);
  }
  if (fixed) lightWorldMetalsV1(worldMetalMaterialsV1(object), null, renderer);
  object.rotation.x = Math.PI / 2;
  const box = new Box3().setFromObject(object), center = box.getCenter(new Vector3()), size = box.getSize(new Vector3()).length();
  const camera = new PerspectiveCamera(35, 1.5, 0.01, 1000);
  camera.up.set(0, 0, 1);
  camera.position.copy(center).add(new Vector3(0.8, -1, 0.7).multiplyScalar(size * 0.9));
  camera.lookAt(center);
  renderer.render(scene, camera);
  const context = renderer.getContext(), pixels = new Uint8Array(480 * 320 * 4);
  context.readPixels(0, 0, 480, 320, context.RGBA, context.UNSIGNED_BYTE, pixels);
  const ground = [pixels[0]!, pixels[1]!, pixels[2]!], values: number[] = [];
  for (let at = 0; at < pixels.length; at += 4) if (ground.some((value, channel) => Math.abs(pixels[at + channel]! - value) > 2)) values.push(0.2126 * pixels[at]! + 0.7152 * pixels[at + 1]! + 0.0722 * pixels[at + 2]!);
  values.sort((a, b) => a - b);
  const image = renderer.domElement.toDataURL("image/png");
  renderer.dispose();
  return { covered: values.length, median: Math.round(values[values.length >> 1] ?? 0), levels: new Set(values.map(Math.round)).size, image };
}

function open(url: string) {
  const loading = createWorldMeshLoading();
  const World = () => {
    const handover = useWorldMeshOpeningV1([url], loading, openWorldGlbSource);
    return (
      <>
        <WorldMeshLoadingPane loading={loading} progress={worldGlbProgress} locale="de" />
        <div style={{ width: 480, height: 320 }}>
          <Canvas frameloop="always" camera={{ position: [6, -8, 5], up: [0, 0, 1] }}>
            <WorldMeshLoadingContext.Provider value={loading}>
              <ambientLight intensity={2} />
              <WorldMeshAsset url={url} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} canCancelSource={worldGlbSourceCanCancel}>
                <GlbInstanceMesh url={url} color="#808080" emissive="#000000" emissiveIntensity={0} opacity={1} borderColor="#ffffff" revision="neutral" pickEnabled={false} />
              </WorldMeshAsset>
              <WorldMeshOpeningHandoverV1 onMounted={() => { (window as any).__handedOver = true; handover(); }} />
            </WorldMeshLoadingContext.Provider>
          </Canvas>
        </div>
      </>
    );
  };
  const host = document.createElement("div");
  document.body.replaceChildren(host);
  createRoot(host).render(<World />);
}

Object.assign(window, { __fixture: { shade, open } });
