/** 🎭️ The stage on a real three.js scene: skinned vertices, picking and bounds against three's own loader and mixer, the
 * exact rest pose after stop, lights, the camera view and the hidden gumball. */
import { worldCameraOwned } from "../../../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts";
import { expect, test } from "bun:test";
import { AnimationMixer, Bone, BufferGeometry, DirectionalLight, Group, Matrix4, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, PointLight, Raycaster, Scene, Skeleton, SkinnedMesh, SpotLight, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { readRigLane, RIG_FRAME } from "../../🧬️lane/🟦️.ts";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import { createRigStage, rigAwaitsStage } from "../../🎭️stage/🟦️.ts";
import { rigFrustum } from "../../📷️view/🟦️.ts";
import { gltfOf, laneOf } from "../🧰️build.ts";
import fixture from "../../🧫️fixtures/🎞️rig.json";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry } as never;
const MESH = 3;

async function staged() {
  const { json, inverse } = gltfOf(fixture, MESH, [0, 1]);
  const source = laneOf(fixture);
  source.skins = [{ joints: [0, 1], inverseBind: { f32: Buffer.from(Float32Array.from(inverse).buffer).toString("base64") } }];
  source.bindings = [{ instance: "node-3-0", node: MESH, skin: 0 }];
  source.lights = [{ node: 1, type: "spot", color: [1, 0.5, 0], intensity: 7, range: null, innerConeAngle: 0.2, outerConeAngle: 0.6 }];
  source.cameras = [{ node: 2, id: "camera-0", name: "Side", type: "orthographic", yfov: 0.7, aspectRatio: null, znear: 0.1, zfar: 100, xmag: 4, ymag: 2 }];
  const lane = readRigLane(JSON.stringify(source)).lane!;
  const oracle = await new GLTFLoader().parseAsync(json, "");
  const skinned = oracle.scene.getObjectByProperty("isSkinnedMesh", true) as SkinnedMesh;
  const scene = new Scene();
  const group = new Group();
  const scaled = (instance: Group, matrix: number[]) => {
    instance.matrixAutoUpdate = false;
    instance.matrix.fromArray(matrix);
    instance.userData.world3dMatrix = matrix;
  };
  const root = new Group();
  root.userData.world3dInstanceId = "node-3-0";
  scaled(root, [...RIG_FRAME]);
  const geometry = skinned.geometry.clone();
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: 2 }));
  root.add(mesh);
  const moving = new Group();
  moving.userData.world3dInstanceId = "node-0-0";
  const rest = new Matrix4().fromArray(RIG_FRAME as number[]).multiply(new Matrix4().makeTranslation(1, 0, 0)).elements.slice();
  scaled(moving, rest);
  group.add(root, moving);
  const handle = new Group();
  handle.userData.gumballHandleKind = "moveX";
  const knob = new Mesh(new BufferGeometry(), new MeshBasicMaterial());
  handle.add(knob);
  const gumball = new Group().add(handle);
  scene.add(group, gumball);
  const camera = new PerspectiveCamera(50, 2);
  camera.position.set(9, 9, 9);
  const controls = { enabled: true };
  const transport = createRigTransportStore();
  transport.send({ type: "clips", clips: lane.clips });
  const stage = createRigStage(kit, lane, transport.get, () => ({ scene, camera, controls, size: { width: 800, height: 400 }, invalidate: () => {} }), group);
  const draw = () => {
    scene.updateMatrixWorld(true);
    (scene.onBeforeRender as () => void)();
  };
  return { lane, oracle, skinned, scene, root, mesh, geometry, moving, rest, gumball, knob, camera, controls, transport, stage, draw };
}

const frame = new Matrix4().fromArray(RIG_FRAME as number[]);

test("posed vertices, picking and bounds match three.js in the scene frame", async () => {
  const it = await staged();
  const mixer = new AnimationMixer(it.oracle.scene);
  mixer.clipAction(it.oracle.animations[0]!).play();
  mixer.setTime(0.75);
  it.oracle.scene.updateMatrixWorld(true);
  it.skinned.skeleton.update();
  it.transport.send({ type: "seek", time: 0.75 });
  it.draw();
  it.mesh.updateWorldMatrix(true, false);
  const expected = [0, 1, 2].map((vertex) => it.skinned.localToWorld(it.skinned.getVertexPosition(vertex, new Vector3())).applyMatrix4(frame));
  const actual = [0, 1, 2].map((vertex) => it.mesh.getVertexPosition(vertex, new Vector3()).applyMatrix4(it.mesh.matrixWorld));
  actual.forEach((point, vertex) => {
    expect(point.distanceTo(expected[vertex]!)).toBeLessThan(1e-4);
    expect(it.mesh.geometry.boundingBox!.clone().expandByScalar(1e-5).containsPoint(point.clone().applyMatrix4(it.mesh.matrixWorld.clone().invert()))).toBe(true);
  });
  const centre = actual[0]!.clone().add(actual[1]!).add(actual[2]!).divideScalar(3);
  const normal = actual[1]!.clone().sub(actual[0]!).cross(actual[2]!.clone().sub(actual[0]!)).normalize();
  const ray = new Raycaster(centre.clone().addScaledVector(normal, 5), normal.clone().negate());
  expect(ray.intersectObject(it.mesh, false)[0]!.point.distanceTo(centre)).toBeLessThan(1e-4);
});

test("node animation moves instance roots; stop restores the exact rest matrices and release the geometry", async () => {
  const it = await staged();
  it.transport.send({ type: "seek", time: 1.5 });
  it.draw();
  const expected = frame.clone().multiply(new Matrix4().makeTranslation(3, 2, 0));
  it.moving.matrix.elements.forEach((value, at) => expect(value).toBeCloseTo(expected.elements[at]!, 6));
  expect([it.moving.userData.world3dPosed, it.root.userData.world3dPosed]).toEqual(["moved", "deformed"]);
  it.transport.send({ type: "stop" });
  it.draw();
  expect(it.moving.matrix.elements).toEqual(it.rest);
  it.stage.release();
  expect(it.mesh.geometry).toBe(it.geometry);
  expect((it.mesh as { isSkinnedMesh?: boolean }).isSkinnedMesh).toBeUndefined();
  expect(it.scene.children.length).toBe(2);
});

test("the gumball is hidden and unpickable only while playing", async () => {
  const it = await staged();
  const raycast = it.knob.raycast;
  it.transport.send({ type: "toggle" });
  it.draw();
  expect([it.gumball.visible, it.knob.raycast === raycast]).toEqual([false, false]);
  it.transport.send({ type: "toggle" });
  it.draw();
  expect([it.gumball.visible, it.knob.raycast === raycast]).toEqual([true, true]);
});

test("the file's light follows its node along its -Z axis", async () => {
  const it = await staged();
  it.draw();
  const light = it.scene.children.find((child) => (child as SpotLight).isSpotLight) as SpotLight;
  expect([light.intensity, light.angle, light.penumbra, light.decay]).toEqual([7, 0.6, 1 - 0.2 / 0.6, 2]);
  const node = it.oracle.scene.getObjectByName("node-1")!;
  it.oracle.scene.updateMatrixWorld(true);
  expect(light.position.distanceTo(node.getWorldPosition(new Vector3()).applyMatrix4(frame))).toBeLessThan(1e-6);
});

test("looking through a glTF camera and back leaves the free view untouched", async () => {
  const it = await staged();
  const before = it.camera.projectionMatrix.clone();
  it.transport.send({ type: "camera", camera: "camera-0" });
  it.draw();
  const oracle = new OrthographicCamera(-4, 4, 2, -2, 0.1, 100);
  it.camera.projectionMatrix.elements.forEach((value, at) => expect(value).toBeCloseTo(oracle.projectionMatrix.elements[at]!, 9));
  expect([it.controls.enabled, (it.camera as { isOrthographicCamera?: boolean }).isOrthographicCamera]).toEqual([false, true]);
  expect(worldCameraOwned(it.camera)).toBe(true);
  it.transport.send({ type: "camera", camera: null });
  it.draw();
  expect([it.controls.enabled, it.camera.position.toArray()]).toEqual([true, [9, 9, 9]]);
  expect(worldCameraOwned(it.camera)).toBe(false);
  it.camera.projectionMatrix.elements.forEach((value, at) => expect(value).toBeCloseTo(before.elements[at]!, 9));
});

test("a perspective frustum equals three.js and keeps the authored width in a narrow viewport", () => {
  const camera = { node: 0, id: "c", name: "", type: "perspective" as const, yfov: 0.8, aspectRatio: 2, znear: 0.5, zfar: null, xmag: 1, ymag: 1 };
  const wide = rigFrustum(camera, 2);
  const three = new PerspectiveCamera((0.8 * 180) / Math.PI, 2, 0.5, wide.far);
  const own = new Matrix4().makePerspective(wide.left, wide.right, wide.top, wide.bottom, wide.near, wide.far);
  own.elements.forEach((value, at) => expect(value).toBeCloseTo(three.projectionMatrix.elements[at]!, 9));
  expect(rigFrustum(camera, 0.5).right).toBeCloseTo(wide.right, 9);
});

test("a page that cannot draw waits for no stage", async () => {
  const { lane } = await staged();
  expect([rigAwaitsStage(lane, true), rigAwaitsStage(lane, false), rigAwaitsStage(null, true)]).toEqual([true, false, false]);
});
