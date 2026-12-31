/** 🎭️ The stage on a real three.js scene: skinned vertices, picking and bounds against three's own loader and mixer, the
 * exact rest pose after stop, lights, the camera view and the hidden gumball. */
import { worldCameraOwned } from "../../../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts";
import { expect, test } from "bun:test";
import { AnimationMixer, Bone, BufferGeometry, DirectionalLight, Float32BufferAttribute, Frustum, Group, Matrix4, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, PointLight, PropertyBinding, Raycaster, Scene, Skeleton, SkinnedMesh, SpotLight, Uint16BufferAttribute, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { readRigLane, RIG_FRAME } from "../../🧬️lane/🟦️.ts";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import { createRigStage, rigAwaitsStage } from "../../🎭️stage/🟦️.ts";
import { rigFrustum } from "../../📷️view/🟦️.ts";
import { base64, gltfOf, laneOf, laneOfGlb } from "../🧰️build.ts";
import fixture from "../../🧫️fixtures/🎞️rig.json";
import { raycastWorldDeformed } from "../../../🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts";
import heldTransform from "./held-transform.json";
import heldDeformationData from "./held-deformation.json";
import controlsReplacement from "./controls-replacement.json";
import cameraDepth from "./camera-depth.json";
import sharedCamera from "../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/shared-camera.json";
import { NodeIO } from "@gltf-transform/core";
import { KHRMaterialsUnlit } from "@gltf-transform/extensions";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry } as never;
const MESH = 3;

async function staged(cameraOverride?: unknown) {
  const { json, inverse } = gltfOf(fixture, MESH, [0, 1]);
  const source = laneOf(fixture);
  source.skins = [{ joints: [0, 1], inverseBind: { f32: Buffer.from(Float32Array.from(inverse).buffer).toString("base64") } }];
  source.bindings = [{ instance: "node-3-0", node: MESH, skin: 0 }];
  source.lights = [{ node: 1, type: "spot", color: [1, 0.5, 0], intensity: 7, range: null, innerConeAngle: 0.2, outerConeAngle: 0.6 }];
  source.cameras = [cameraOverride ?? { node: 2, id: "camera-0", name: "Side", type: "orthographic", yfov: 0.7, aspectRatio: null, znear: 0.1, zfar: 100, xmag: 4, ymag: 2 }];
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
  let activeControls = controls;
  const transport = createRigTransportStore();
  transport.send({ type: "clips", clips: lane.clips });
  const stage = createRigStage(kit, lane, transport.get, () => ({ scene, camera, controls: activeControls, size: { width: 800, height: 400 }, invalidate: () => {} }), group);
  const draw = () => {
    scene.updateMatrixWorld(true);
    (scene.onBeforeRender as () => void)();
  };
  return { lane, oracle, skinned, scene, root, mesh, geometry, moving, rest, gumball, knob, camera, controls, replaceControls: (next: { enabled: boolean }) => { activeControls = next; }, transport, stage, draw };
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

test("an animated GPU instance retains its authored local offset", async () => {
  const it = await staged();
  const offset = new Matrix4().makeTranslation(4, 5, 6);
  expect(it.stage.update({ ...it.lane, instanceOffsets: new Map([["node-0-0", { node: 0, matrix: offset.elements }]]) })).toBe(true);
  it.transport.send({ type: "seek", time: 1.5 });
  it.draw();
  const expected = frame.clone().multiply(new Matrix4().makeTranslation(3, 2, 0)).multiply(offset);
  it.moving.matrix.elements.forEach((value, at) => expect(value).toBeCloseTo(expected.elements[at]!, 6));
  it.stage.release();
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
  const camera = { node: 0, id: "c", name: "", type: "perspective" as const, yfov: 0.8, aspectRatio: 2, znear: 0.5, zfar: 100, xmag: 1, ymag: 1 };
  const wide = rigFrustum(camera, 2);
  const three = new PerspectiveCamera((0.8 * 180) / Math.PI, 2, 0.5, wide.far);
  const own = new Matrix4().makePerspective(wide.left, wide.right, wide.top, wide.bottom, wide.near, wide.far);
  own.elements.forEach((value, at) => expect(value).toBeCloseTo(three.projectionMatrix.elements[at]!, 9));
  expect(rigFrustum(camera, 0.5).right).toBeCloseTo(wide.right, 9);
});

test("a file camera without a far plane admits distant geometry and releases the free projection", async () => {
  const { camera: authored, finiteFar, samples } = cameraDepth;
  const infinite = await staged(authored);
  const finite = await staged({ ...authored, zfar: finiteFar });
  const free = infinite.camera.projectionMatrix.clone();
  const freeFar = infinite.camera.far;
  for (const stage of [infinite, finite]) {
    stage.transport.send({ type: "camera", camera: authored.id });
    stage.draw();
  }

  expect(infinite.camera.far).toBe(Infinity);
  const scale = 1 / Math.tan(authored.yfov / 2);
  const infiniteOracle = new Matrix4().set(
    scale / authored.aspectRatio, 0, 0, 0,
    0, scale, 0, 0,
    0, 0, -1, -2 * authored.znear,
    0, 0, -1, 0,
  );
  const finiteOracle = new PerspectiveCamera(authored.yfov * 180 / Math.PI, authored.aspectRatio, authored.znear, finiteFar);
  infinite.camera.projectionMatrix.elements.forEach((value, at) => expect(value).toBeCloseTo(infiniteOracle.elements[at]!, 9));
  finite.camera.projectionMatrix.elements.forEach((value, at) => expect(value).toBeCloseTo(finiteOracle.projectionMatrix.elements[at]!, 9));
  for (const [stage, mode] of [[infinite, "infiniteVisible"], [finite, "finiteVisible"]] as const) {
    const frustum = new Frustum().setFromProjectionMatrix(stage.camera.projectionMatrix);
    expect(stage.camera.projectionMatrixInverse.elements.every(Number.isFinite)).toBe(true);
    for (const sample of samples) {
      expect(frustum.containsPoint(new Vector3(0, 0, -sample.distance))).toBe(sample[mode]);
    }
  }

  infinite.transport.send({ type: "camera", camera: null });
  infinite.draw();
  expect(infinite.camera.projectionMatrix.elements).toEqual(free.elements);
  expect(infinite.camera.far).toBe(freeFar);
});

test("a page that cannot draw waits for no stage", async () => {
  const { lane } = await staged();
  expect([rigAwaitsStage(lane, true), rigAwaitsStage(lane, false), rigAwaitsStage(null, true)]).toEqual([true, false, false]);
});

test("shared camera definitions select independent projections and release the free view", async () => {
  const oracle = await new GLTFLoader().parseAsync(JSON.stringify(sharedCamera.document), "");
  const io = new NodeIO().registerExtensions([KHRMaterialsUnlit]);
  const model = await io.readJSON({ json: sharedCamera.document as Parameters<NodeIO["readJSON"]>[0]["json"], resources: {} });
  expect(model.getRoot().listCameras()).toHaveLength(1);
  const bytes = await io.writeBinary(model);
  const all = laneOfGlb(bytes);
  const marker = new Vector3(0.15, 0.1, 0);
  const rendered = marker.clone().applyMatrix4(new Matrix4().fromArray([...RIG_FRAME]));
  const projectedX: number[] = [];
  for (const view of sharedCamera.views) {
    const indices = new Set(view.cameras.map(camera => camera.node));
    const lane = readRigLane(JSON.stringify({ ...all, cameras: all.cameras.filter((camera: { node: number }) => indices.has(camera.node)) })).lane!;
    expect(lane.cameras.map(camera => camera.id)).toEqual(view.cameras.map(camera => camera.id));
    const scene = new Scene();
    const group = new Group();
    scene.add(group);
    const camera = new PerspectiveCamera(50, 2);
    camera.position.set(9, 9, 9);
    const controls = { enabled: true };
    const transport = createRigTransportStore();
    const stage = createRigStage(kit, lane, transport.get, () => ({ scene, camera, controls, size: { width: 800, height: 400 }, invalidate: () => {} }), group);
    try {
      oracle.scenes[view.scene]!.updateMatrixWorld(true);
      for (const selected of view.cameras) {
        const expected = oracle.scenes[view.scene]!.getObjectByName(PropertyBinding.sanitizeNodeName(selected.name)) as PerspectiveCamera;
        expect(expected.isPerspectiveCamera).toBe(true);
        expected.aspect = 2;
        expected.updateProjectionMatrix();
        transport.send({ type: "camera", camera: selected.id });
        stage.apply();
        const actual = rendered.clone().project(camera);
        const prediction = marker.clone().project(expected);
        expect(actual.distanceTo(prediction)).toBeLessThan(1e-6);
        expect(controls.enabled).toBe(false);
        projectedX.push(actual.x);
      }
      transport.send({ type: "camera", camera: null });
      stage.apply();
      expect([controls.enabled, camera.position.toArray()]).toEqual([true, [9, 9, 9]]);
    } finally {
      stage.release();
    }
  }
  expect(new Set(projectedX.map(value => Math.round(value * 100))).size).toBe(3);
});

for (const row of controlsReplacement) test(row.name, async () => {
  const it = await staged();
  it.controls.enabled = row.oldEnabled;
  const replacement = { enabled: row.newEnabled };
  let released = false;
  try {
    it.transport.send({ type: "camera", camera: "camera-0" }); it.draw();
    expect(it.controls.enabled).toBe(false);
    it.replaceControls(replacement); it.draw();
    expect(replacement.enabled).toBe(false);
    expect(it.controls.enabled).toBe(row.oldEnabled);
    if (row.end === "free") { it.transport.send({ type: "camera", camera: null }); it.draw(); }
    else { it.stage.release(); released = true; }
    expect(replacement.enabled).toBe(row.newEnabled);
    expect(worldCameraOwned(it.camera)).toBe(false);
  } finally { if (!released) it.stage.release(); }
});


test("detached animated instances retire their pose and can be reattached", async () => {
  const row = (await import("./detached-instance.json")).default;
  const it = await staged();
  try {
    it.transport.send({ type: "seek", time: row.time });
    it.draw();
    const posedGeometry = it.mesh.geometry;
    const posedVertex = it.mesh.getVertexPosition(0, new Vector3());
    let disposed = false;
    posedGeometry.addEventListener("dispose", () => { disposed = true; });
    const group = it.root.parent!;
    const movingPose = it.moving.matrix.elements.slice();
    group.remove(it.root);
    it.draw();
    expect(it.mesh.geometry === it.geometry).toBe(true);
    expect(disposed).toBe(true);
    expect((it.mesh as { isSkinnedMesh?: boolean }).isSkinnedMesh).toBeUndefined();
    expect(it.root.userData.world3dPosed).toBeUndefined();
    expect(it.moving.userData.world3dPosed).toBe("moved");
    expect(it.moving.matrix.elements).toEqual(movingPose);
    group.remove(it.moving);
    it.draw();
    expect(it.moving.userData.world3dPosed).toBeUndefined();
    expect(it.moving.matrix.elements).toEqual(it.rest);
    group.add(it.root, it.moving);
    it.draw();
    expect(it.mesh.geometry).not.toBe(it.geometry);
    expect(it.root.userData.world3dPosed).toBe("deformed");
    expect(it.moving.userData.world3dPosed).toBe("moved");
    expect(it.mesh.getVertexPosition(0, new Vector3()).distanceTo(posedVertex)).toBeLessThan(1e-6);
  } finally { it.stage.release(); }
});


test("replacing a mesh retires the old deformation while posing its replacement", async () => {
  const it = await staged();
  try {
    it.transport.send({ type: "seek", time: 0.75 });
    it.draw();
    const posed = it.mesh.getVertexPosition(0, new Vector3());
    const replacement = new Mesh(it.geometry, new MeshBasicMaterial());
    it.root.remove(it.mesh);
    it.root.add(replacement);
    it.draw();
    expect(it.mesh.geometry === it.geometry).toBe(true);
    expect((it.mesh as { isSkinnedMesh?: boolean }).isSkinnedMesh).toBeUndefined();
    expect(replacement.geometry === it.geometry).toBe(false);
    expect(replacement.getVertexPosition(0, new Vector3()).distanceTo(posed)).toBeLessThan(1e-6);
  } finally { it.stage.release(); }
});


test("stepping from between frames reaches the adjacent Three.js pose", async () => {
  const rows = (await import("../⏯️transport/frame-step.json")).default;
  const it = await staged();
  try {
    const mixer = new AnimationMixer(it.oracle.scene);
    mixer.clipAction(it.oracle.animations[0]!).play();
    for (const row of rows.slice(0, 2)) {
      it.transport.send({ type: "seek", time: row.start });
      it.transport.send({ type: "step", frames: row.button === "Previous frame" ? -1 : 1 });
      it.draw();
      mixer.setTime(row.expected);
      it.oracle.scene.updateMatrixWorld(true);
      it.skinned.skeleton.update();
      it.mesh.updateWorldMatrix(true, false);
      const expected = it.skinned.localToWorld(it.skinned.getVertexPosition(0, new Vector3())).applyMatrix4(frame);
      const actual = it.mesh.getVertexPosition(0, new Vector3()).applyMatrix4(it.mesh.matrixWorld);
      expect(actual.distanceTo(expected)).toBeLessThan(1e-4);
    }
  } finally { it.stage.release(); }
});

function heldDeformation() {
  const identity = new Matrix4().toArray();
  const encoded = laneOf({
    nodes: [0, heldDeformationData.jointX].map(x => ({
      parent: -1, translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [],
    })),
    clips: [{ id: "held", name: "Held", channels: [{
      node: 1, path: "translation", interpolation: "LINEAR", times: [0, 1],
      values: [heldDeformationData.jointX, 0, 0, heldDeformationData.jointX, 0, 0],
    }] }],
  });
  encoded.frame = identity;
  encoded.skins = [{ joints: [1], inverseBind: { f32: base64(identity) } }];
  encoded.bindings = [{ instance: "node-0-0", node: 0, skin: 0 }];

  const scene = new Scene();
  const group = new Group();
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const source = new BufferGeometry();
  source.setAttribute("position", new Float32BufferAttribute(heldDeformationData.positions, 3));
  source.setAttribute("skinIndex", new Uint16BufferAttribute(new Uint16Array(12), 4));
  source.setAttribute("skinWeight", new Float32BufferAttribute([1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0], 4));
  source.setIndex([0, 1, 2]);
  const material = new MeshBasicMaterial();
  const mesh = new Mesh(source, material);
  root.add(mesh); group.add(root); scene.add(group);

  const camera = new PerspectiveCamera();
  const store = createRigTransportStore();
  const lane = readRigLane(JSON.stringify(encoded)).lane!;
  store.send({ type: "clips", clips: lane.clips });
  const stage = createRigStage(kit, lane, store.get, () => ({ scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {} }), group);
  const draw = () => { scene.updateMatrixWorld(true); stage.apply(); };
  draw();
  const release = () => { stage.release(); source.dispose(); material.dispose(); };
  return { mesh, source, material, camera, store, lane, stage, draw, release };
}

test("held deformation keeps its bones and bounds when only the view redraws", () => {
  const { mesh, camera, draw, release } = heldDeformation();
  try {
    const bounds = mesh.geometry.boundingBox!;
    const original = bounds.getBoundingSphere;
    let recomputed = 0;
    bounds.getBoundingSphere = function (sphere) { recomputed += 1; return original.call(this, sphere); };
    for (let at = 0; at < heldDeformationData.repeat; at++) {
      camera.position.x = at;
      draw();
    }
    expect(recomputed).toBe(0);
    mesh.position.x = heldDeformationData.meshOffset;
    draw();
    expect(recomputed).toBe(1);
    draw();
    expect(recomputed).toBe(1);
  } finally { release(); }
});

test("moving a skinned mesh while its pose holds refreshes the exact picking hierarchy", () => {
  const { mesh, source, material, draw, release } = heldDeformation();
  const ray = new Raycaster(new Vector3().fromArray(heldDeformationData.ray), new Vector3(0, 0, -1));
  const oracle = new Mesh(source, material);
  oracle.position.x = heldDeformationData.jointX;
  oracle.updateMatrixWorld(true);
  const reference = ray.intersectObject(oracle)[0]!;
  const hit = () => {
    const hits: ReturnType<Raycaster["intersectObject"]> = [];
    raycastWorldDeformed(mesh as Parameters<typeof raycastWorldDeformed>[0], ray as Parameters<typeof raycastWorldDeformed>[1], hits as Parameters<typeof raycastWorldDeformed>[2]);
    return hits[0]?.point.toArray();
  };
  try {
    expect(hit()).toEqual(reference.point.toArray());
    mesh.position.x = heldDeformationData.meshOffset;
    draw();
    expect(hit()).toEqual(reference.point.toArray());
    expect(hit()).toEqual(reference.point.toArray());
  } finally { release(); }
});

test("pausing at the same time restores exact picking without recomputing the deformation", () => {
  const { mesh, store, draw, release } = heldDeformation();
  const ray = new Raycaster(new Vector3().fromArray(heldDeformationData.ray), new Vector3(0, 0, -1));
  const intersection = () => {
    const hits: ReturnType<Raycaster["intersectObject"]> = [];
    raycastWorldDeformed(mesh as Parameters<typeof raycastWorldDeformed>[0], ray as Parameters<typeof raycastWorldDeformed>[1], hits as Parameters<typeof raycastWorldDeformed>[2]);
    return hits[0];
  };
  try {
    store.send({ type: "toggle" });
    draw();
    expect(intersection()?.point.toArray()).toEqual([0.75, 0.25, 0]);
    expect(intersection()?.faceIndex).toBeUndefined();
    const bounds = mesh.geometry.boundingBox!;
    const original = bounds.getBoundingSphere;
    let recomputed = 0;
    bounds.getBoundingSphere = function (sphere) { recomputed += 1; return original.call(this, sphere); };

    store.send({ type: "toggle" });
    draw();
    expect(intersection()?.faceIndex).toBe(0);
    expect(recomputed).toBe(0);
  } finally { release(); }
});

test("a stage-owned bone texture is updated when the joint matrix changes", () => {
  const { mesh, camera, lane, stage, draw, release } = heldDeformation();
  const { skeleton } = mesh as Mesh & { readonly skeleton: Skeleton };
  skeleton.update();
  skeleton.computeBoneTexture();
  const oracle = new Skeleton(skeleton.bones, skeleton.boneInverses);
  const texture = skeleton.boneTexture!;
  const versions = [texture.version];
  const submit = () => {
    draw();
    skeleton.update();
    oracle.update();
    expect(skeleton.boneMatrices.subarray(0, oracle.boneMatrices.length)).toEqual(oracle.boneMatrices);
    versions.push(texture.version);
  };
  try {
    camera.position.x = 1;
    submit();
    mesh.position.x = heldDeformationData.meshOffset;
    submit();
    const nodes = lane.nodes.map((node, at) => at === 1 ? { ...node, translation: [heldDeformationData.jointEditX, 0, 0] } : node);
    expect(stage.update({ ...lane, nodes })).toBe(true);
    submit();
    submit();
    expect(versions.slice(1).map((version, at) => version - versions[at]!)).toEqual(heldDeformationData.boneTextureUpdates);
  } finally { release(); oracle.dispose(); }
});

test("rigid nodes and file lights avoid redundant updates while the camera redraws a held pose", async () => {
  const view = await staged();
  try {
    view.transport.send({ type: "seek", time: heldTransform.time });
    view.draw();
    const matrix = view.moving.matrix.clone();
    const light = view.scene.getObjectByProperty("isSpotLight", true) as SpotLight;
    const lightPosition = light.position.clone();
    const lightDirection = light.target.position.clone();

    let nodeUpdates = 0;
    let lightUpdates = 0;
    const move = view.moving.updateMatrixWorld;
    const illuminate = light.updateMatrixWorld;
    view.moving.updateMatrixWorld = function (force) { nodeUpdates += 1; move.call(this, force); };
    light.updateMatrixWorld = function (force) { lightUpdates += 1; illuminate.call(this, force); };

    for (let at = 0; at < heldTransform.repeatedDraws; at++) {
      view.camera.position.x += heldTransform.cameraX;
      view.stage.apply();
    }
    expect(view.moving.matrix.equals(matrix)).toBe(true);
    expect(light.position.equals(lightPosition)).toBe(true);
    expect(light.target.position.equals(lightDirection)).toBe(true);
    expect(nodeUpdates).toBe(0);
    expect(lightUpdates).toBe(0);

    view.moving.matrix.makeTranslation(heldTransform.externalOffset, 0, 0);
    view.stage.apply();
    expect(view.moving.matrix.equals(matrix)).toBe(true);
    expect(nodeUpdates).toBe(heldTransform.forcedUpdates);
    expect(lightUpdates).toBe(0);

    view.transport.send({ type: "seek", time: 0 });
    view.stage.apply();
    expect(lightUpdates).toBe(heldTransform.forcedUpdates);
    expect(light.target.position.equals(lightDirection)).toBe(false);
    expect(view.moving.matrix.equals(matrix)).toBe(false);
  } finally { view.stage.release(); }
});
