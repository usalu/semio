import assert from "node:assert/strict";
import { Document, NodeIO } from "@gltf-transform/core";
import { KHRLightsPunctual, type Light } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";
import sceneAuthoring from "./pages-scene-authoring.json" with { type: "json" };

export { sceneAuthoring };
type Stage = "base" | "camera" | "light";
const lightsExtension = "KHR_lights_punctual";
const sceneIO = () => new NodeIO().registerExtensions([KHRLightsPunctual]);

export async function verifyAuthoredScene(bytes: Uint8Array, stage: Stage) {
  const report = await validateBytes(bytes, { format: "glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const io = sceneIO();
  const wire = await io.binaryToJSON(bytes);
  const lights = wire.json.extensions?.[lightsExtension] as { lights?: unknown[] } | undefined;
  assert.equal(lights?.lights?.length ?? 0, stage === "light" ? 1 : 0);
  assert.equal(wire.json.extensionsUsed?.includes(lightsExtension) ?? false, stage === "light");
  const root = (await io.readJSON(wire)).getRoot();
  const scene = root.getDefaultScene() ?? root.listScenes()[0];
  assert.ok(scene, "The GLB must have an active scene");
  const expected = sceneAuthoring;
  const roots = scene.listChildren();
  const base = roots.find(node => node.getName() === expected.baseNode);
  assert.deepEqual(base?.getTranslation(), expected.baseTranslation);
  const addedNode = stage === "base" ? [] : [expected[stage].node];
  const names = [expected.baseNode, ...addedNode].sort();
  assert.deepEqual(roots.map(node => node.getName()).sort(), names);
  assert.deepEqual(root.listNodes().map(node => node.getName()).sort(), names);

  const cameras = root.listCameras();
  assert.equal(cameras.length, stage === "camera" ? 1 : 0);
  if (stage === "camera") {
    const node = roots.find(node => node.getName() === expected.camera.node);
    const lens = node?.getCamera();
    assert.ok(lens);
    assert.equal(lens, cameras[0]);
    assert.deepEqual(
      [lens.getType(), lens.getXMag(), lens.getYMag(), lens.getZNear(), lens.getZFar()],
      [expected.camera.projection, expected.camera.xmag, expected.camera.ymag, expected.camera.znear, expected.camera.zfar],
    );
  }

  const extension = root.listExtensionsUsed().find(candidate => candidate.extensionName === lightsExtension);
  assert.equal(extension !== undefined, stage === "light");
  if (stage === "light") {
    const node = roots.find(candidate => candidate.getName() === expected.light.node);
    const light = node?.getExtension<Light>(lightsExtension);
    assert.ok(light);
    assert.deepEqual(
      [light.getType(), light.getIntensity(), light.getColor(), light.getInnerConeAngle(), light.getOuterConeAngle()],
      [expected.light.kind, expected.light.intensity, expected.light.color, expected.light.innerConeAngle, expected.light.outerConeAngle],
    );
  }
}

export async function checkSceneAuthoringOracle() {
  const io = sceneIO();
  const reference = async (stage: Stage) => {
    const doc = new Document();
    const scene = doc.createScene();
    doc.getRoot().setDefaultScene(scene);
    scene.addChild(doc.createNode("root").setTranslation([1, 2, 3]));
    if (stage === "camera") {
      const lens = doc.createCamera().setType("orthographic").setXMag(2).setYMag(2).setZNear(0.01).setZFar(1000);
      scene.addChild(doc.createNode("camera").setCamera(lens));
    }
    if (stage === "light") {
      const light = doc.createExtension(KHRLightsPunctual).createLight()
        .setType("spot").setIntensity(100).setInnerConeAngle(0).setOuterConeAngle(Math.PI / 4);
      scene.addChild(doc.createNode("spot").setExtension(lightsExtension, light));
    }
    return io.writeBinary(doc);
  };
  const stages = ["base", "camera", "light"] as const;
  const samples = await Promise.all(stages.map(reference));
  for (const [index, stage] of stages.entries()) {
    await verifyAuthoredScene(samples[index]!, stage);
    await assert.rejects(verifyAuthoredScene(samples[(index + 1) % stages.length]!, stage));
  }
  console.log(JSON.stringify({ stage: "scene-authoring-oracle-checked", glbBytes: samples.map(bytes => bytes.byteLength) }));
}
