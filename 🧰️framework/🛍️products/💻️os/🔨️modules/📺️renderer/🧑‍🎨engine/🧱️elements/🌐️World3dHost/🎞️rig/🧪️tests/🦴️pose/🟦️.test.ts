/** 🦴️ World matrices, morph weights and skinned vertices against three.js: GLTFLoader and AnimationMixer read the same document. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { AnimationMixer, LoopOnce, Matrix4, Vector3, type Object3D, type SkinnedMesh } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { readRigLane } from "../../🧬️lane/🟦️.ts";
import { createRigPose, poseRig, rigEmptyBox, rigGrowBox, rigJointBoxes, rigMultiply } from "../../🦴️pose/🟦️.ts";
import { gltfOf, laneOf, laneOfGlb } from "../🧰️build.ts";
import fixture from "../../🧫️fixtures/🎞️rig.json";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

const EXAMPLES = resolve(import.meta.dirname, "../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/📚️examples/");

async function compare(lane: ReturnType<typeof readRigLane>["lane"] & object, source: string | ArrayBuffer) {
  const gltf = await new GLTFLoader().parseAsync(source, "");
  const nodes = (await gltf.parser.getDependencies("node")) as Object3D[];
  const pose = createRigPose(lane);
  for (const [index, clip] of lane.clips.entries()) {
    const mixer = new AnimationMixer(gltf.scene);
    const action = mixer.clipAction(gltf.animations[index]!);
    action.setLoop(LoopOnce, 1);
    action.clampWhenFinished = true;
    action.play();
    for (const share of [0, 0.1, 0.25, 0.4, 0.5, 0.75, 0.9, 1]) {
      const time = clip.duration * share;
      mixer.setTime(time);
      gltf.scene.updateMatrixWorld(true);
      poseRig(lane, pose, clip, time);
      nodes.forEach((node, at) => node.matrixWorld.elements.forEach((value, element) => expect(pose.world[at * 16 + element]!).toBeCloseTo(value, 4)));
      nodes.forEach((node, at) => {
        const morphed = node.getObjectByProperty("isMesh", true) as SkinnedMesh | undefined;
        if (!lane.nodes[at]!.weights.length || !morphed?.morphTargetInfluences) return;
        morphed.morphTargetInfluences.forEach((value, target) => expect(pose.weights[at]![target]!).toBeCloseTo(value, 5));
      });
    }
    mixer.stopAllAction();
  }
  return { gltf, nodes, pose };
}

test("every interpolation and the morph weights match three.js", async () => {
  const { json } = gltfOf(fixture, 3, [0, 1]);
  await compare(readRigLane(JSON.stringify(laneOf(fixture))).lane!, json);
});

test("skinned vertices match three.js and stay inside the joint boxes", async () => {
  const { json, inverse } = gltfOf(fixture, 3, [0, 1]);
  const source = laneOf(fixture);
  source.skins = [{ joints: [0, 1], inverseBind: { f32: Buffer.from(Float32Array.from(inverse).buffer).toString("base64") } }];
  const lane = readRigLane(JSON.stringify(source)).lane!;
  const { gltf, nodes, pose } = await compare(lane, json);
  const mesh = nodes[3]!.getObjectByProperty("isSkinnedMesh", true) as SkinnedMesh;
  const mixer = new AnimationMixer(gltf.scene);
  mixer.clipAction(gltf.animations[0]!).play();
  mixer.setTime(0.75);
  gltf.scene.updateMatrixWorld(true);
  mesh.skeleton.update();
  mesh.morphTargetInfluences!.fill(0);
  poseRig(lane, pose, lane.clips[0]!, 0.75);
  const geometry = mesh.geometry;
  const boxes = rigJointBoxes(geometry.getAttribute("position").array, geometry.getAttribute("skinIndex").array, geometry.getAttribute("skinWeight").array, 2);
  const bounds = rigEmptyBox();
  boxes.forEach((box, slot) => rigGrowBox(bounds, box, pose.joints[0]!, slot * 16));
  for (let vertex = 0; vertex < 3; vertex += 1) {
    const expected = mesh.localToWorld(mesh.getVertexPosition(vertex, new Vector3()));
    const rest = new Vector3().fromBufferAttribute(geometry.getAttribute("position") as never, vertex);
    const actual = new Vector3();
    for (let slot = 0; slot < 4; slot += 1) {
      const joint = geometry.getAttribute("skinIndex").getComponent(vertex, slot);
      const matrix = pose.joints[0]!.slice(joint * 16, joint * 16 + 16);
      const moved = new Vector3(matrix[0]! * rest.x + matrix[4]! * rest.y + matrix[8]! * rest.z + matrix[12]!, matrix[1]! * rest.x + matrix[5]! * rest.y + matrix[9]! * rest.z + matrix[13]!, matrix[2]! * rest.x + matrix[6]! * rest.y + matrix[10]! * rest.z + matrix[14]!);
      actual.addScaledVector(moved, geometry.getAttribute("skinWeight").getComponent(vertex, slot));
    }
    expect(actual.distanceTo(expected)).toBeLessThan(1e-4);
    actual.toArray().forEach((value, axis) => {
      expect(value).toBeGreaterThanOrEqual(bounds[axis]! - 1e-6);
      expect(value).toBeLessThanOrEqual(bounds[axis + 3]! + 1e-6);
    });
  }
});

test("matrix products match three.js", () => {
  const out = new Float64Array(16);
  const a = [1, 2, 0, 0, 0, 1, 3, 0, 4, 0, 1, 0, 5, 6, 7, 1];
  const b = [0, 1, 0, 0, -1, 0, 0, 0, 0, 0, 2, 0, 1, 1, 1, 1];
  rigMultiply(out, 0, a, 0, b, 0);
  expect([...out]).toEqual(new Matrix4().fromArray(a).multiply(new Matrix4().fromArray(b)).elements);
});

for (const name of ["🦴️figure-skin/🖼️assets/🧊️figure-skin.glb", "🫧️morph-weight/🖼️assets/🧊️morph-weight.glb", "💡️lights-cameras/🖼️assets/🧊️lights-cameras.glb"]) test(`example ${name.split("/")[0]}`, async () => {
  const bytes = new Uint8Array(readFileSync(resolve(EXAMPLES, name)));
  const { lane, problems } = readRigLane(JSON.stringify(laneOfGlb(bytes)));
  expect(problems).toEqual([]);
  expect(lane!.clips.length + lane!.cameras.length).toBeGreaterThan(0);
  await compare(lane!, bytes.slice().buffer);
});
