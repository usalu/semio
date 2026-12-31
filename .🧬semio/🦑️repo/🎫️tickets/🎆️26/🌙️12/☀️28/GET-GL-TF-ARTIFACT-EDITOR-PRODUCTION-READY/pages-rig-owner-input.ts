import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Document, NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";

type PlaybackSpec = { name: string; camera: string; duration: number };

export async function makeRigOwnerInputs() {
  const relative = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧪️tests/⏯️transport/rig-open.json";
  const fixture = await Bun.file(resolve(relative)).json() as { before: PlaybackSpec; after: PlaybackSpec };
  const make = async (spec: PlaybackSpec, durations: readonly number[]) => {
    const io = new NodeIO();
    const document = new Document();
    const buffer = document.createBuffer();
    const accessor = (type: "SCALAR" | "VEC3", values: number[]) =>
      document.createAccessor().setBuffer(buffer).setType(type).setArray(Float32Array.from(values));
    const primitive = document.createPrimitive().setAttribute("POSITION", accessor("VEC3", [-1, -0.75, 0, 1, -0.75, 0, 0, 1, 0]));
    const title = `${spec.name} marker`;
    const model = document.createNode(title).setMesh(document.createMesh().addPrimitive(primitive));
    const lens = document.createCamera().setType("perspective").setYFov(0.7).setZNear(0.1).setZFar(100);
    const cameraNode = document.createNode(spec.camera).setCamera(lens).setTranslation([0, 0, 5]);
    for (const duration of durations) {
      const sampler = document.createAnimationSampler()
        .setInput(accessor("SCALAR", [0, duration])).setOutput(accessor("VEC3", [0, 0, 0, 1, 0, 0]));
      const channel = document.createAnimationChannel().setTargetNode(model).setTargetPath("translation").setSampler(sampler);
      document.createAnimation(spec.name).addChannel(channel).addSampler(sampler);
    }
    document.getRoot().setDefaultScene(document.createScene().addChild(model).addChild(cameraNode));

    const bytes = await io.writeBinary(document);
    const report = await validateBytes(bytes, { format: "glb" });
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
    const root = (await io.readBinary(bytes)).getRoot();
    const anim = root.listAnimations();
    assert.deepEqual(anim.map(item => item.getName()), durations.map(() => spec.name));
    assert.deepEqual(root.listNodes().filter(node => node.getCamera()).map(node => node.getName()), [spec.camera]);
    assert.deepEqual(anim.map(item => Array.from(item.listSamplers()[0]!.getInput()!.getArray()!)), durations.map(duration => [0, duration]));
    return { spec, title, bytes, durations };
  };
  return Promise.all([make(fixture.before, [fixture.before.duration, fixture.before.duration * 2]), make(fixture.after, [fixture.after.duration])]);
}
