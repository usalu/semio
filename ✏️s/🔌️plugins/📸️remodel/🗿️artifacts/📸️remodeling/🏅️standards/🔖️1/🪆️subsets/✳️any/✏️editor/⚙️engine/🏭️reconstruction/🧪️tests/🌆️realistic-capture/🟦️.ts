/** 🌆️ The ray distances and lens projections of the realistic captures against three.js. */
import { expect, test } from "bun:test";
import { Box3, CylinderGeometry, DoubleSide, Mesh, MeshBasicMaterial, PerspectiveCamera, Ray, Raycaster, Sphere, TorusGeometry, Vector3 } from "three";
import fixture from "../🧫️fixtures/🌆️realistic-captures.json";

type Shape = (typeof fixture.oracle.shapes)[number] & { radius?: number; half?: number[]; halfHeight?: number; major?: number; minor?: number };

const vector = (value: number[]) => new Vector3(value[0], value[1], value[2]);

const distance = (shape: Shape, origin: Vector3, direction: Vector3): number | null => {
  const ray = new Ray(origin, direction);
  const centre = vector(shape.centre);
  if (shape.kind === "sphere" || shape.kind === "box") {
    const hit = shape.kind === "sphere" ? ray.intersectSphere(new Sphere(centre, shape.radius!), new Vector3()) : ray.intersectBox(new Box3(centre.clone().sub(vector(shape.half!)), centre.clone().add(vector(shape.half!))), new Vector3());
    return hit ? hit.distanceTo(origin) : null;
  }
  const geometry = shape.kind === "cylinder" ? new CylinderGeometry(shape.radius, shape.radius, 2 * shape.halfHeight!, 2048) : new TorusGeometry(shape.major, shape.minor, 256, 2048).rotateX(Math.PI / 2);
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  mesh.position.copy(centre);
  mesh.updateMatrixWorld();
  const hit = new Raycaster(origin, direction).intersectObject(mesh)[0];
  return hit ? hit.distance : null;
};

test("the fixture ray distances are three.js's", () => {
  for (const shape of fixture.oracle.shapes as Shape[]) {
    for (const { origin, direction, distance: expected } of shape.rays) {
      const found = distance(shape, vector(origin), vector(direction).normalize());
      if (expected === null) expect(found, shape.kind).toBeNull();
      else expect(Math.abs(found! - expected), `${shape.kind} ${origin}`).toBeLessThan(1e-3);
    }
  }
});

test("the fixture pixels are the three.js camera space bent by the Brown-Conrady radial terms", () => {
  const { fx, fy, cx, cy, k1, k2, centre, target, points } = fixture.oracle.projection;
  const camera = new PerspectiveCamera();
  camera.position.copy(vector(centre));
  camera.lookAt(vector(target));
  camera.updateMatrixWorld();
  for (const { point, pixel } of points) {
    const local = camera.worldToLocal(vector(point));
    const [x, y] = [local.x / -local.z, -local.y / -local.z];
    const radial = 1 + k1 * (x * x + y * y) + k2 * (x * x + y * y) ** 2;
    expect(fx * x * radial + cx).toBeCloseTo(pixel.x, 6);
    expect(fy * y * radial + cy).toBeCloseTo(pixel.y, 6);
  }
});
