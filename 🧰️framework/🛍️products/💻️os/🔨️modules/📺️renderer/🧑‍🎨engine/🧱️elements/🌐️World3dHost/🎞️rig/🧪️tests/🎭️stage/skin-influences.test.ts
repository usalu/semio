import { expect, test } from "bun:test";
import { Bone, BufferGeometry, DirectionalLight, DoubleSide, Group, LineBasicMaterial, LineSegments, Matrix4, Mesh, MeshBasicMaterial, MeshDepthMaterial, PerspectiveCamera, PointLight, Points, PointsMaterial, Raycaster, Scene, Skeleton, SkinnedMesh, SpotLight, Vector3 } from "three";
import { geometryFromMesh } from "../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldSkinInfluences, worldSkinVertex } from "../../🦴️pose/🦵️influences/🟦️.ts";
import { rigJointBoxes } from "../../🦴️pose/🟦️.ts";
import { raycastWorldMorphLine, raycastWorldMorphPoints } from "../../../🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts";
import { worldSurfaceRaycast } from "../../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { readRigLane } from "../../🧬️lane/🟦️.ts";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import { createWorldSkinTexture } from "../../🦵️gpu-skin/🟦️.ts";
import { createRigStage } from "../../🎭️stage/🟦️.ts";
import { base64, laneOf } from "../🧰️build.ts";
import fixture from "./skin-influences.json";

const vertices = fixture.positions.length / 3;
const jointData = () => ({
  joints: new Uint32Array(Array.from({ length: vertices }, () => fixture.joints).flat()),
  weights: new Float32Array(Array.from({ length: vertices }, () => fixture.weights).flat()),
});

test("glTF skinning preserves second and third joint sets in the renderer", () => {
  const { joints, weights } = jointData();
  const geometry = geometryFromMesh({ positions: fixture.positions, indices: fixture.indices, normals: [], joints, weights });
  try {
    expect(geometry.getAttribute("skinIndex").array.slice(0, 4)).toEqual(Uint16Array.from(fixture.joints.slice(0, 4)));
    expect(geometry.getAttribute("skinWeight").array.slice(0, 4)).toEqual(Float32Array.from(fixture.weights.slice(0, 4)));
    const layout = worldSkinInfluences(geometry)!;
    expect(layout.stride).toBe(fixture.joints.length);
    expect(layout.joints).toEqual(Uint16Array.from(joints));
    expect(layout.weights).toBe(weights);
    const bounds = rigJointBoxes(fixture.positions, layout.joints, layout.weights, fixture.translations.length, layout.stride);
    expect([...bounds[5]!]).toEqual([0, 0, 0, 0, 1, 1]);
    const independent = fixture.weights.reduce((posed, weight, slot) => posed.addScaledVector(
      new Vector3().applyMatrix4(new Matrix4().makeTranslation(fixture.translations[fixture.joints[slot]!]!, 0, 0)),
      weight,
    ), new Vector3());
    expect(independent.x).toBe(fixture.expectedTranslation);
    const matrices = fixture.translations.flatMap(x => new Matrix4().makeTranslation(x, 0, 0).elements);
    const sample = worldSkinVertex(layout, matrices, new Matrix4(), new Matrix4());
    expect(sample(0, new Vector3()).toArray()).toEqual(independent.toArray());
  } finally { geometry.dispose(); }
});

test("joint sets follow expanded corners and normalize across all sets", () => {
  const { joints, weights } = jointData();
  const order = [2, 0, 1];
  for (let slot = 0; slot < fixture.joints.length; slot++) {
    joints[2 * fixture.joints.length + slot] = 3;
    weights[2 * fixture.joints.length + slot] = 0;
    weights[slot] = weights[slot]! * 2;
  }
  const geometry = geometryFromMesh({
    positions: fixture.positions, indices: order, normals: [], joints, weights,
    attributes: { uv: { domain: "corner", semantic: "uv", interpolation: "linear", values: [[0, 0], [1, 0], [0, 1]] } },
  });
  try {
    const layout = worldSkinInfluences(geometry)!;
    expect(layout.joints[0]).toBe(3);
    expect([...layout.weights.slice(0, layout.stride)]).toEqual([1, ...Array(layout.stride - 1).fill(0)]);
    expect([...layout.weights.slice(layout.stride, layout.stride * 2)]).toEqual(fixture.weights);
    expect([...weights.slice(0, layout.stride)]).toEqual(fixture.weights.map(weight => weight * 2));
  } finally { geometry.dispose(); }
});

test("the layered stage picks the exact pose and retires GPU owners on context loss", () => {
  const identity = new Matrix4().elements;
  const nodes = fixture.translations.map(x => ({ parent: -1, translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [] }));
  const source = laneOf({ nodes, clips: [] });
  source.frame = identity;
  source.skins = [{ joints: fixture.translations.map((_, slot) => slot), inverseBind: { f32: base64(nodes.flatMap(() => identity)) } }];
  source.bindings = [{ instance: "node-0-0", node: 0, skin: 0 }];
  const reading = readRigLane(JSON.stringify(source));
  expect(reading.problems).toHaveLength(0);

  const canvas = new EventTarget();
  const scene = new Scene();
  const group = new Group();
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const geometry = geometryFromMesh({ positions: fixture.positions, indices: fixture.indices, normals: [], ...jointData() });
  const firstMaterial = new MeshBasicMaterial({ side: DoubleSide });
  const nextMaterial = new MeshBasicMaterial({ side: DoubleSide, color: 0xff0000 });
  const mesh = new Mesh(geometry, firstMaterial);
  const customDepth = new MeshDepthMaterial();
  mesh.customDepthMaterial = customDepth;
  mesh.castShadow = true;
  mesh.raycast = worldSurfaceRaycast;
  root.add(mesh);
  group.add(root);
  scene.add(group);
  const camera = new PerspectiveCamera();
  const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry } as never;
  const stage = createRigStage(kit, reading.lane!, createRigTransportStore().get, () => ({
    scene, camera, controls: null,
    gl: { domElement: canvas, capabilities: { maxTextureSize: 4 }, shadowMap: { enabled: true }, getContext: () => ({
      MAX_ARRAY_TEXTURE_LAYERS: 0x88ff, getParameter: () => 2,
    }) },
    size: { width: 800, height: 600 }, invalidate: () => {},
  }), group);
  let clonesDisposed = 0;
  try {
    scene.updateMatrixWorld(true);
    stage.apply();
    expect(mesh.material).not.toBe(firstMaterial);
    expect(mesh.customDepthMaterial).not.toBe(customDepth);
    expect(mesh.customDistanceMaterial?.type).toBe("MeshDistanceMaterial");
    expect(mesh.getVertexPosition(0, new Vector3()).toArray()).toEqual([fixture.expectedTranslation, 0, 0]);
    expect(mesh.geometry.boundingBox!.max.x).toBe(fixture.translations.at(-1)!);
    const ray = new Raycaster(new Vector3(10, 0.25, 0.25), new Vector3(-1, 0, 0));
    expect(ray.intersectObject(mesh)[0]?.point.x).toBe(fixture.expectedTranslation);

    (mesh.material as MeshBasicMaterial).addEventListener("dispose", () => { clonesDisposed += 1; });
    mesh.material = nextMaterial;
    stage.apply();
    expect(clonesDisposed).toBe(1);
    expect(mesh.material).not.toBe(nextMaterial);
    expect((mesh.material as MeshBasicMaterial).color.getHex()).toBe(0xff0000);
    (mesh.material as MeshBasicMaterial).addEventListener("dispose", () => { clonesDisposed += 1; });
    nextMaterial.color.setHex(0x0000ff);
    stage.apply();
    expect((mesh.material as MeshBasicMaterial).color.getHex()).toBe(0x0000ff);

    const beforeLoss = mesh.material;
    expect(canvas.dispatchEvent(new Event("webglcontextlost", { cancelable: true }))).toBe(false);
    expect(clonesDisposed).toBe(2);
    expect(mesh.material).toBe(nextMaterial);
    expect(mesh.customDepthMaterial).toBe(customDepth);
    expect(mesh.geometry).toBe(geometry);
    stage.apply();
    expect(mesh.material).toBe(nextMaterial);

    canvas.dispatchEvent(new Event("webglcontextrestored"));
    stage.apply();
    expect(mesh.material).not.toBe(nextMaterial);
    expect(mesh.material).not.toBe(beforeLoss);
    expect(mesh.getVertexPosition(0, new Vector3()).toArray()).toEqual([fixture.expectedTranslation, 0, 0]);
    (mesh.material as MeshBasicMaterial).addEventListener("dispose", () => { clonesDisposed += 1; });
  } finally { stage.release(); }
  expect(clonesDisposed).toBe(3);
  expect(mesh.material).toBe(nextMaterial);
  expect(mesh.customDepthMaterial).toBe(customDepth);
  expect(mesh.customDistanceMaterial).toBeUndefined();
  customDepth.dispose();
  expect(mesh.geometry).toBe(geometry);
  firstMaterial.dispose();
  nextMaterial.dispose();
  geometry.dispose();
});

test("authored lines and points pick where their later joints place them as playback advances", () => {
  const identity = new Matrix4().elements;
  const nodes = fixture.translations.map(x => ({ parent: -1, translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [] }));
  const movingJoint = nodes.length - 1;
  const source = laneOf({ nodes, clips: [{ id: "swing", name: "Swing", channels: [{
    path: "translation", node: movingJoint, interpolation: "LINEAR", times: [0, 2], values: [8, 0, 0, 16, 0, 0],
  }] }] });
  source.frame = identity;
  source.skins = [{ joints: fixture.translations.map((_, slot) => slot), inverseBind: { f32: base64(nodes.flatMap(() => identity)) } }];
  source.bindings = [{ instance: "node-0-0", node: 0, skin: 0 }];
  const reading = readRigLane(JSON.stringify(source));
  expect(reading.problems).toHaveLength(0);

  const scene = new Scene();
  const camera = new PerspectiveCamera();
  const group = new Group();
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const make = (mode: "lines" | "points") => geometryFromMesh({
    mode, positions: fixture.positions, indices: [0, 1], normals: [], ...jointData(),
  });
  const line = new LineSegments(make("lines"), new LineBasicMaterial());
  const points = new Points(make("points"), new PointsMaterial());
  root.add(line, points);
  group.add(root);
  scene.add(group);
  line.raycast = raycastWorldMorphLine;
  points.raycast = raycastWorldMorphPoints;
  const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry } as never;
  const transport = createRigTransportStore();
  transport.send({ type: "clips", clips: reading.lane!.clips });
  const stage = createRigStage(kit, reading.lane!, transport.get, () => ({
    scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {},
  }), group);
  const ray = new Raycaster(new Vector3(3, 0, 5), new Vector3(0, 0, -1), 0, 10);
  ray.params.Points!.threshold = 0.03;
  ray.params.Line!.threshold = 0.03;
  try {
    scene.updateMatrixWorld(true);
    transport.send({ type: "toggle" });
    stage.apply();
    expect(line.visible).toBe(true);
    expect(points.visible).toBe(true);
    for (const stroke of [line, points]) expect(ray.intersectObject(stroke)[0]?.point.x).toBe(3);
    transport.send({ type: "seek", time: 1 });
    stage.apply();
    for (const stroke of [line, points]) expect(ray.intersectObject(stroke)).toHaveLength(0);
    ray.ray.origin.x = 4;
    for (const stroke of [line, points]) expect(ray.intersectObject(stroke)[0]?.point.x).toBe(4);
  } finally { stage.release(); }
  for (const stroke of [line, points]) {
    stroke.material.dispose();
    stroke.geometry.dispose();
  }
});

test("an influence table larger than a texture keeps its exact address across array slices", () => {
  const { joints, weights } = jointData();
  const stride = fixture.joints.length;
  const input = { stride, joints: Uint16Array.from(joints), weights };
  expect(() => createWorldSkinTexture(input, 4, 1)).toThrow(/texture limit/);
  const skin = createWorldSkinTexture(input, 4, 2);
  try {
    expect(skin.layered).toBe(true);
    const { width, height, depth, data } = skin.texture.image;
    expect([width, height, depth]).toEqual([4, 3, 2]);
    for (let vertex = 0; vertex < fixture.positions.length / 3; vertex++) {
      for (let set = 0; set < stride / 4; set++) {
        const influence = vertex * stride + set * 4;
        const index = influence / 2;
        const row = Math.floor(index / width);
        const slice = Math.floor(row / height);
        const at = ((slice * height + row % height) * width + (index % width)) * 4;
        expect([...data.slice(at, at + 4)]).toEqual([...joints.slice(influence, influence + 4)]);
        expect([...data.slice(at + 4, at + 8)]).toEqual([...weights.slice(influence, influence + 4)]);
      }
    }
  } finally { skin.dispose(); }
});
