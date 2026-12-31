import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Document, NodeIO } from "@gltf-transform/core";
import { KHRMaterialsUnlit } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";

const marker = "Third joint set marker";
const lens = "Joint weights camera";
const shift = 4;
const duration = 1;

export async function makeSkinPagesInput() {
  const fixture = JSON.parse(await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧪️tests/🎭️stage/skin-influences.json", "utf8")) as { joints: number[]; weights: number[] };
  const doc = new Document();
  const buffer = doc.createBuffer();
  const accessor = (type: "SCALAR" | "VEC3" | "VEC4", values: Float32Array<ArrayBuffer> | Uint16Array<ArrayBuffer>) =>
    doc.createAccessor().setBuffer(buffer).setType(type).setArray(values);
  const primary = [-1.6, -0.5, 0, -0.6, -0.5, 0, -1.1, 0.6, 0];
  const unlit = doc.createExtension(KHRMaterialsUnlit);
  const material = doc.createMaterial().setBaseColorFactor([1, 0.04, 0.04, 1]).setDoubleSided(true).setExtension("KHR_materials_unlit", unlit.createUnlit());
  const primitive = doc.createPrimitive().setAttribute("POSITION", accessor("VEC3", new Float32Array(primary))).setMaterial(material);
  const sets = fixture.joints.length / 4;
  for (let set = 0; set < sets; set++) {
    const replicate = (values: number[]) => Array.from({ length: 3 }, () => values.slice(set * 4, set * 4 + 4)).flat();
    primitive.setAttribute(`JOINTS_${set}`, accessor("VEC4", new Uint16Array(replicate(fixture.joints))));
    primitive.setAttribute(`WEIGHTS_${set}`, accessor("VEC4", new Float32Array(replicate(fixture.weights))));
  }

  const skeleton = doc.createNode("Bone hierarchy");
  const skin = doc.createSkin().setSkeleton(skeleton);
  const joints = Array.from({ length: Math.max(...fixture.joints) + 1 }, (_, index) => {
    const joint = doc.createNode(`Joint ${index}`);
    skeleton.addChild(joint);
    skin.addJoint(joint);
    return joint;
  });
  const thirdSetJoint = fixture.joints.at(-4)!;
  const model = doc.createNode(marker).setMesh(doc.createMesh().addPrimitive(primitive)).setSkin(skin);
  const camera = doc.createCamera().setType("orthographic").setXMag(3).setYMag(2).setZNear(0.1).setZFar(100);
  const cameraNode = doc.createNode(lens).setCamera(camera).setTranslation([0, 0, 5]);
  const sampler = doc.createAnimationSampler()
    .setInput(accessor("SCALAR", new Float32Array([0, duration])))
    .setOutput(accessor("VEC3", new Float32Array([0, 0, 0, shift, 0, 0])));
  const channel = doc.createAnimationChannel().setSampler(sampler).setTargetNode(joints[thirdSetJoint]!).setTargetPath("translation");
  doc.createAnimation("Third-set translation").addChannel(channel).addSampler(sampler);
  doc.getRoot().setDefaultScene(doc.createScene().addChild(model).addChild(skeleton).addChild(cameraNode));

  const verify = async (bytes: Uint8Array) => {
    const report = await validateBytes(bytes, { format: "glb" });
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
    const read = await new NodeIO().registerExtensions([KHRMaterialsUnlit]).readBinary(bytes);
    const target = read.getRoot().listNodes().find(node => node.getName() === marker)?.getMesh()?.listPrimitives()[0];
    assert.ok(target);
    for (let set = 0; set < sets; set++) {
      for (const [semantic, expectedValues] of [["JOINTS", fixture.joints], ["WEIGHTS", fixture.weights]] as const) {
        const expected = Array.from({ length: 3 }, () => expectedValues.slice(set * 4, set * 4 + 4)).flat();
        assert.deepEqual(Array.from(target.getAttribute(`${semantic}_${set}`)?.getArray() ?? []), expected);
      }
    }
    const skinChannel = read.getRoot().listAnimations()[0]?.listChannels()[0];
    assert.equal(skinChannel?.getTargetNode()?.getName(), `Joint ${thirdSetJoint}`);
    assert.deepEqual(Array.from(skinChannel?.getSampler()?.getOutput()?.getArray() ?? []), [0, 0, 0, shift, 0, 0]);
  };

  const bytes = await new NodeIO().registerExtensions([KHRMaterialsUnlit]).writeBinary(doc);
  await verify(bytes);
  const translation = fixture.weights[fixture.weights.length - 4]! * shift;
  assert.equal(translation, 1);
  return { bytes, marker, lens, translation, verify };
}
