import { expect, test } from "bun:test";
import { AnimationClip, AnimationMixer, Bone, BufferGeometry, DirectionalLight, Group, LineBasicMaterial, LineSegments, Matrix4, Mesh, NumberKeyframeTrack, PerspectiveCamera, PointLight, Points, PointsMaterial, Raycaster, Scene, Skeleton, SkinnedMesh, SpotLight, Vector3 } from "three";
import { geometryFromMesh } from "../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { markWorldDeformed, raycastWorldMorphLine, raycastWorldMorphPoints } from "../../../🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts";
import { readRigLane } from "../../🧬️lane/🟦️.ts";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import { createRigStage } from "../../🎭️stage/🟦️.ts";
import { worldDrawnScene } from "../../🔲️drawn/🟦️.ts";
import { laneOf } from "../🧰️build.ts";
import fixture from "./morph-strokes.json";

const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry } as never;

test("glTF point and line morph preview preserves authored strokes and retires the outlined pose", () => {
  const lane = readRigLane(JSON.stringify(laneOf({
    nodes: [{ parent: -1, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [0] }],
    clips: [{ id: "animation-0", name: "Stroke shift", channels: [{
      node: 0, path: "weights", interpolation: "LINEAR", times: fixture.times, values: fixture.weights,
    }] }],
  }))).lane!;
  const geometry = (mode: "lines" | "points") => geometryFromMesh({
    mode, positions: fixture.basePositions, indices: [0, 1], normals: [],
    morphs: [{ positions: fixture.morphPositions }],
  });
  const scene = new Scene();
  const group = new Group();
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const line = new LineSegments(geometry("lines"), new LineBasicMaterial());
  const points = new Points(geometry("points"), new PointsMaterial());
  const nativeLine = line.geometry;
  const nativePoints = points.geometry;
  const generated = new LineSegments(new BufferGeometry(), new LineBasicMaterial());
  root.add(line, points, generated);
  group.add(root);
  scene.add(group);
  const camera = new PerspectiveCamera();
  const store = createRigTransportStore();
  store.send({ type: "clips", clips: lane.clips });
  line.raycast = raycastWorldMorphLine;
  points.raycast = raycastWorldMorphPoints;
  const stage = createRigStage(kit, lane, store.get, () => ({ scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {} }), group);
  const oracle = new Mesh(nativeLine);
  const mixer = new AnimationMixer(oracle);
  const channel = new NumberKeyframeTrack(".morphTargetInfluences[0]", fixture.times, fixture.weights);
  mixer.clipAction(new AnimationClip("Morph", fixture.times[1], [channel])).play();
  try {
    mixer.setTime(fixture.seek);
    store.send({ type: "seek", time: fixture.seek });
    scene.updateMatrixWorld(true);
    stage.apply();

    expect(line.visible).toBe(true);
    expect(points.visible).toBe(true);
    expect(generated.visible).toBe(false);
    expect(oracle.morphTargetInfluences?.[0]).toBe(fixture.expectedWeight);
    expect(line.morphTargetInfluences).toEqual(oracle.morphTargetInfluences!);
    expect(points.morphTargetInfluences).toEqual(oracle.morphTargetInfluences!);
    const expected = oracle.getVertexPosition(0, new Vector3());
    for (const stroke of [line, points]) {
      const ray = new Raycaster(new Vector3(expected.x, expected.y, 3), new Vector3(0, 0, -1), 0, 10);
      ray.params.Line!.threshold = 0.03;
      ray.params.Points!.threshold = 0.03;
      expect(ray.intersectObject(stroke)[0]?.point.x).toBeCloseTo(expected.x, 6);
      ray.ray.origin.x = fixture.basePositions[0]!;
      expect(ray.intersectObject(stroke)).toHaveLength(0);
    }
    const drawn = worldDrawnScene(group as never, [{ id: root.userData.world3dInstanceId, meshId: "stroke" }], []);
    expect(drawn.meshes[0]?.data?.positions.length).toBe(48);
    expect(line.geometry).not.toBe(nativeLine);
    expect(points.geometry).not.toBe(nativePoints);
  } finally { stage.release(); }
  expect(line.geometry).toBe(nativeLine);
  expect(points.geometry).toBe(nativePoints);
  expect(generated.visible).toBe(true);
});

test("large moving strokes use their posed box and held strokes pick the actual geometry", () => {
  const count = 4100;
  const repeated = (pattern: number[]) => Array.from({ length: count * 3 }, (_, at) => pattern[at % pattern.length]!);
  const geometry = geometryFromMesh({
    mode: "points", positions: repeated(fixture.basePositions), indices: Array.from({ length: count }, (_, at) => at), normals: [],
    morphs: [{ positions: repeated(fixture.morphPositions) }],
  });
  const points = new Points(geometry, new PointsMaterial());
  points.raycast = raycastWorldMorphPoints;
  points.morphTargetInfluences![0] = fixture.expectedWeight;
  geometry.computeBoundingBox();
  const shift = fixture.morphPositions[0]! * fixture.expectedWeight;
  geometry.boundingBox!.translate(new Vector3(shift, 0, 0));

  const ray = new Raycaster(new Vector3(shift, 0, 3), new Vector3(0, 0, -1), 0, 10);
  ray.params.Points!.threshold = 0.03;
  markWorldDeformed(geometry, null);
  expect(ray.intersectObject(points)).toHaveLength(1);
  ray.ray.origin.x = fixture.basePositions[0]!;
  expect(ray.intersectObject(points)).toHaveLength(0);

  markWorldDeformed(geometry, "held");
  ray.ray.origin.x = shift;
  expect(ray.intersectObject(points)).toHaveLength(0);
  ray.ray.origin.x = shift + fixture.basePositions[0]!;
  expect(ray.intersectObject(points)).toHaveLength(count / 2);
  expect(points.geometry).toBe(geometry);
  points.material.dispose();
  geometry.dispose();
});
