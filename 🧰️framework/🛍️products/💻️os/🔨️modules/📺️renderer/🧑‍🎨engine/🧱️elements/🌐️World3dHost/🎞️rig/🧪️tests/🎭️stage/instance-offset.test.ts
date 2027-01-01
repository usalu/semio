import { expect, test } from "bun:test";
import { AnimationMixer, Bone, BufferGeometry, DirectionalLight, Group, Matrix4, Mesh, MeshBasicMaterial, PerspectiveCamera, PointLight, Scene, Skeleton, SkinnedMesh, SpotLight, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { readRigLane, RIG_FRAME } from "../../🧬️lane/🟦️.ts";
import { rigAnimatedInstances } from "../../🔲️drawn/🟦️.ts";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import { createRigStage } from "../../🎭️stage/🟦️.ts";
import { gltfOf, laneOf } from "../🧰️build.ts";
import rig from "../../🧫️fixtures/🎞️rig.json";
import fixture from "./instance-offset.json";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};
const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry } as never;
const frame = new Matrix4().fromArray(RIG_FRAME as number[]);
const close = (actual: ArrayLike<number>, expected: ArrayLike<number>) => Array.from(expected).forEach((value, i) => expect(actual[i]!).toBeCloseTo(value, 5));

test("animated node and ancestor retain each authored instance transform", async () => {
  const source = laneOf(rig);
  source.instanceOffsets = fixture.instances.map(({ id, ...row }) => ({ instance: id, ...row }));
  const reading = readRigLane(JSON.stringify(source));
  expect(reading.problems).toEqual([]);
  const lane = reading.lane!;
  const marked = rigAnimatedInstances(fixture.instances.map(row => ({ id: row.id, interactionId: "node-1", meshId: "mesh" })), lane);
  expect(marked.every(row => row.animated)).toBe(true);
  const oracle = await new GLTFLoader().parseAsync(gltfOf(rig, 3, [0, 1]).json, "");
  const oracleNode = oracle.scene.getObjectByName("node-1")!;
  oracle.scene.updateMatrixWorld(true);
  const scene = new Scene(), group = new Group();
  const roots = fixture.instances.map(row => {
    const root = new Group(); root.matrixAutoUpdate = false;
    const rest = frame.clone().multiply(oracleNode.matrixWorld).multiply(new Matrix4().fromArray(row.matrix)).toArray();
    root.matrix.fromArray(rest); root.userData.world3dMatrix = rest; root.userData.world3dInstanceId = row.id;
    root.add(new Mesh(new BufferGeometry(), new MeshBasicMaterial())); group.add(root); return root;
  });
  scene.add(group);
  const camera = new PerspectiveCamera(), transport = createRigTransportStore();
  transport.send({ type: "clips", clips: lane.clips });
  const stage = createRigStage(kit, lane, transport.get, () => ({ scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {} }), group);
  try {
    const mixer = new AnimationMixer(oracle.scene); mixer.clipAction(oracle.animations[0]!).play(); mixer.setTime(fixture.time); oracle.scene.updateMatrixWorld(true);
    transport.send({ type: "seek", time: fixture.time }); scene.updateMatrixWorld(true); stage.apply();
    roots.forEach((root, index) => {
      close(root.matrix.elements, frame.clone().multiply(oracleNode.matrixWorld).multiply(new Matrix4().fromArray(fixture.instances[index]!.matrix)).elements);
      expect([...root.position.toArray(), ...root.quaternion.toArray(), ...root.scale.toArray()].every(Number.isFinite)).toBe(true);
    });
    const changed = structuredClone(source);
    changed.instanceOffsets[0].matrix = [1, 2];
    const next = readRigLane(JSON.stringify(changed));
    expect(next.lane!.invalidInstanceOffsets.has(fixture.instances[0]!.id)).toBe(true);
    expect(stage.update(next.lane!)).toBe(true);
    scene.updateMatrixWorld(true); stage.apply();
    close(roots[0]!.matrix.elements, roots[0]!.userData.world3dMatrix);
    stage.release();
    roots.forEach(root => close(root.matrix.elements, root.userData.world3dMatrix));
  } finally { stage.release(); }
});

test("skinned instances retain local offsets after joint and morph deformation", async () => {
  const transformed = structuredClone(rig);
  transformed.nodes[3]!.parent = 0;
  transformed.nodes[3]!.translation = [0.7, -0.5, 1.2];
  const { json, inverse } = gltfOf(transformed, 3, [0, 1]);
  const source = laneOf(transformed); source.instanceOffsets = [{ instance: fixture.skin.id, node: fixture.skin.node, matrix: fixture.skin.matrix }];
  source.skins = [{ joints: [0, 1], inverseBind: { f32: Buffer.from(Float32Array.from(inverse).buffer).toString("base64") } }];
  source.bindings = [{ instance: fixture.skin.id, node: fixture.skin.node, skin: 0 }];
  const lane = readRigLane(JSON.stringify(source)).lane!;
  const oracle = await new GLTFLoader().parseAsync(json, "");
  const original = oracle.scene.getObjectByProperty("isSkinnedMesh", true) as SkinnedMesh;
  const scene = new Scene(), group = new Group(), root = new Group();
  root.matrixAutoUpdate = false; root.userData.world3dInstanceId = fixture.skin.id;
  const offset = new Matrix4().fromArray(fixture.skin.matrix);
  oracle.scene.updateMatrixWorld(true);
  const oracleNode = oracle.scene.getObjectByName("node-3")!;
  const rest = frame.clone().multiply(oracleNode.matrixWorld).multiply(offset).toArray();
  root.matrix.fromArray(rest); root.userData.world3dMatrix = rest;
  const mesh = new Mesh(original.geometry.clone(), new MeshBasicMaterial());
  mesh.position.set(0.3, -0.2, 0.4); mesh.rotation.z = 0.25;
  root.add(mesh); group.add(root); scene.add(group);
  const camera = new PerspectiveCamera(), transport = createRigTransportStore(); transport.send({ type: "clips", clips: lane.clips });
  const stage = createRigStage(kit, lane, transport.get, () => ({ scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {} }), group);
  try {
    const mixer = new AnimationMixer(oracle.scene);
    mixer.clipAction(oracle.animations[0]!).play();
    for (const time of fixture.skinSamples) {
      mixer.setTime(time);
      oracle.scene.updateMatrixWorld(true);
      original.skeleton.update();
      transport.send({ type: "seek", time });
      scene.updateMatrixWorld(true);
      stage.apply();
      const bounds = mesh.geometry.boundingBox!.clone().expandByScalar(1e-4);
      for (let index = 0; index < 3; index++) {
        const expected = original.localToWorld(original.getVertexPosition(index, new Vector3())).applyMatrix4(oracleNode.matrixWorld.clone().invert()).applyMatrix4(offset).applyMatrix4(oracleNode.matrixWorld).applyMatrix4(frame);
        const local = mesh.getVertexPosition(index, new Vector3());
        expect(bounds.containsPoint(local)).toBe(true);
        expect(local.applyMatrix4(mesh.matrixWorld).distanceTo(expected)).toBeLessThan(1e-4);
      }
    }
  } finally { stage.release(); mesh.geometry.dispose(); (mesh.material as MeshBasicMaterial).dispose(); }
});
