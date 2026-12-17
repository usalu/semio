import { BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";

type Point = [number, number, number];
type Pose = { position: Point; target: Point; up: Point | null; fov: number; zoom: number; projection: { kind?: string } | null };
type MeshRecord = {
  id: string;
  data?: { positions: number[]; indices: number[]; faceIds?: number[]; edgePositions?: number[]; edgeIds?: number[]; vertexIds?: number[]; componentReferences?: { face?: string[]; edge?: string[]; vertex?: string[] } };
};
type SceneInstance = { meshId: string; position: Point; rotation: [number, number, number, number]; scale: Point };
type Hit = { x: number; y: number; ordinal: number; target: string; distance: number };

async function mountedPickScene(surface: import("playwright").Locator) {
  const [poseText, meshText, instanceText, bounds] = await Promise.all([
    surface.getAttribute("data-viewport-camera-json"),
    surface.getAttribute("data-meshes-json"),
    surface.getAttribute("data-instances-json"),
    surface.locator("canvas").boundingBox(),
  ]);
  if (!poseText || !meshText || !instanceText || !bounds) throw Error("The live Model scene is incomplete");
  const pose = JSON.parse(poseText) as Pose;
  if (!pose.fov || (pose.projection?.kind && pose.projection.kind !== "perspective")) throw Error("Expected the Model's perspective camera");
  const camera = new PerspectiveCamera(pose.fov, bounds.width / bounds.height);
  camera.position.set(...pose.position);
  if (pose.up) camera.up.set(...pose.up);
  camera.zoom = pose.zoom;
  camera.lookAt(new Vector3(...pose.target));
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld(true);

  const records = new Map((JSON.parse(meshText) as MeshRecord[]).map(record => [record.id, record.data]));
  const material = new MeshBasicMaterial();
  const faces = (JSON.parse(instanceText) as SceneInstance[]).flatMap(instance => {
    const data = records.get(instance.meshId);
    if (!data?.faceIds || !data.componentReferences?.face) return [];
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(data.positions, 3));
    geometry.setIndex(data.indices);
    const mesh = new Mesh(geometry, material);
    mesh.position.set(...instance.position);
    mesh.quaternion.set(...instance.rotation);
    mesh.scale.set(...instance.scale);
    mesh.updateMatrixWorld(true);
    return [{ mesh, data, key: instance.meshId }];
  });
  const project = (screen: Vector3, ordinal: number, target: string): Hit => ({
    x: bounds.x + (screen.x + 1) * bounds.width / 2,
    y: bounds.y + (1 - screen.y) * bounds.height / 2,
    ordinal,
    target,
    distance: Math.hypot(screen.x, screen.y),
  });
  return {
    camera, bounds, faces, project,
    dispose() {
      for (const { mesh } of faces) mesh.geometry.dispose();
      material.dispose();
    },
  };
}

const isVisible = (screen: Vector3) => Math.abs(screen.x) < 0.94 && Math.abs(screen.y) < 0.94 && Math.abs(screen.z) < 1;

export async function visibleSolidVertex(surface: import("playwright").Locator, solidId: string, maximumOrdinal: number) {
  const scene = await mountedPickScene(surface);
  try {
    const solid = scene.faces.find(record => record.key === "solid-" + solidId);
    if (!solid?.data.vertexIds) throw Error("The visible solid has no authored vertex provenance");
    const positions = solid.mesh.geometry.getAttribute("position");
    const points = solid.data.vertexIds.flatMap((ordinal, index) => {
      const target = solid.data.componentReferences?.vertex?.[ordinal];
      if (!target) return [];
      const world = new Vector3().fromBufferAttribute(positions, index).applyMatrix4(solid.mesh.matrixWorld);
      const screen = world.clone().project(scene.camera);
      return [{ world, screen, hit: scene.project(screen, ordinal, target) }];
    });
    const objects = scene.faces.map(record => record.mesh);
    const raycaster = new Raycaster();
    for (const point of points.sort((a, b) => a.hit.distance - b.hit.distance)) {
      if (point.hit.ordinal >= maximumOrdinal || !isVisible(point.screen)) continue;
      if (points.some(other => other !== point && Math.hypot(point.hit.x - other.hit.x, point.hit.y - other.hit.y) < 12)) continue;
      raycaster.setFromCamera(new Vector2(point.screen.x, point.screen.y), scene.camera);
      const [hit] = raycaster.intersectObjects(objects, false);
      if (!hit || hit.distance + 0.002 >= raycaster.ray.origin.distanceTo(point.world)) return point.hit;
    }
    throw Error("No authored corner can be picked separately from its neighbors");
  } finally {
    scene.dispose();
  }
}

export async function visibleSolidFace(surface: import("playwright").Locator, solidId: string) {
  const scene = await mountedPickScene(surface);
  try {
    const solid = scene.faces.find(record => record.key === "solid-" + solidId);
    if (!solid?.data.faceIds) throw Error("The visible solid has no authored face provenance");
    const V = solid.mesh.geometry.getAttribute("position");
    const raycaster = new Raycaster();
    const choices: Hit[] = [];
    const objects = scene.faces.map(record => record.mesh);
    for (const [number, ordinal] of solid.data.faceIds.entries()) {
      const target = solid.data.componentReferences?.face?.[ordinal];
      if (!target) continue;
      const triangle = solid.data.indices.slice(number * 3, number * 3 + 3);
      const vertices = triangle.map(index => new Vector3().fromBufferAttribute(V, index));
      const center = vertices.reduce((sum, vertex) => sum.add(vertex), new Vector3()).divideScalar(3);
      const screen = center.applyMatrix4(solid.mesh.matrixWorld).project(scene.camera);
      if (!isVisible(screen)) continue;
      raycaster.setFromCamera(new Vector2(screen.x, screen.y), scene.camera);
      const [hit] = raycaster.intersectObjects(objects, false);
      if (hit?.object !== solid.mesh || hit.faceIndex == null || solid.data.faceIds[hit.faceIndex] !== ordinal) continue;
      choices.push(scene.project(screen, ordinal, target));
    }
    const best = choices.sort((a, b) => a.distance - b.distance)[0];
    if (!best) throw Error("No authored face of the solid is visible from the Model camera");
    return best;
  } finally {
    scene.dispose();
  }
}

export async function visibleSolidEdge(surface: import("playwright").Locator, solidId: string, ordinals: ReadonlySet<number>) {
  const scene = await mountedPickScene(surface);
  try {
    const solid = scene.faces.find(record => record.key === "solid-" + solidId);
    if (!solid?.data.edgePositions || !solid.data.edgeIds) throw Error("The visible solid has no authored edge provenance");
    const raycaster = new Raycaster();
    const objects = scene.faces.map(record => record.mesh);
    const choices: Hit[] = [];
    for (const [segment, ordinal] of solid.data.edgeIds.entries()) {
      const target = solid.data.componentReferences?.edge?.[ordinal];
      if (!target || !ordinals.has(ordinal)) continue;
      const positions = solid.data.edgePositions;
      const a = new Vector3().fromArray(positions, segment * 6).applyMatrix4(solid.mesh.matrixWorld);
      const b = new Vector3().fromArray(positions, segment * 6 + 3).applyMatrix4(solid.mesh.matrixWorld);
      const center = a.clone().lerp(b, 0.5);
      const screen = center.clone().project(scene.camera);
      if (!isVisible(screen)) continue;
      const p = a.project(scene.camera), q = b.project(scene.camera);
      const length = Math.hypot((p.x - q.x) * scene.bounds.width / 2, (p.y - q.y) * scene.bounds.height / 2);
      if (length < 8) continue;
      raycaster.setFromCamera(new Vector2(screen.x, screen.y), scene.camera);
      const [hit] = raycaster.intersectObjects(objects, false);
      if (hit && hit.distance + 0.002 < raycaster.ray.origin.distanceTo(center)) continue;
      choices.push(scene.project(screen, ordinal, target));
    }
    const best = choices.sort((a, b) => a.distance - b.distance)[0];
    if (!best) throw Error("No authored edge of the requested perimeter is visible");
    return best;
  } finally {
    scene.dispose();
  }
}
