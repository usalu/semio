import { expect, test } from "bun:test";
import loadManifold, { type Manifold } from "manifold-3d";
import { Box3, BoxGeometry, CylinderGeometry, Matrix4, Sphere, SphereGeometry, Vector3 } from "three";
import fixture from "../🧫️fixtures/measurement-laws.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold: Solid } = wasm;

type Shape = { kind: string; size?: number[]; radius?: number; height?: number; major?: number; minor?: number; rotate: number[]; translate: number[] };

function placement({ rotate, translate }: Shape) {
  const [x, y, z] = rotate.map((degrees) => (degrees * Math.PI) / 180);
  return new Matrix4()
    .makeTranslation(translate[0], translate[1], translate[2])
    .multiply(new Matrix4().makeRotationZ(z))
    .multiply(new Matrix4().makeRotationY(y))
    .multiply(new Matrix4().makeRotationX(x));
}

function box(shape: Shape): Manifold {
  return Solid.cube(shape.size as [number, number, number])
    .rotate(shape.rotate as [number, number, number])
    .translate(shape.translate as [number, number, number]);
}

function ball(shape: Shape) {
  return new Sphere(new Vector3().applyMatrix4(placement(shape)), shape.radius!);
}

function surface(shape: Shape, u: number, v: number): Vector3 {
  const turn = 2 * Math.PI * u;
  const around = (radius: number, z: number) => new Vector3(radius * Math.cos(turn), radius * Math.sin(turn), z);
  if (shape.kind === "cylinder") return around(shape.radius!, v < 0.5 ? 0 : shape.height!);
  if (shape.kind === "cone") return v < 0.5 ? around(shape.radius!, 0) : new Vector3(0, 0, shape.height!);
  if (shape.kind === "torus") return around(shape.major! + shape.minor! * Math.cos(2 * Math.PI * v), shape.minor! * Math.sin(2 * Math.PI * v));
  if (shape.kind === "sphere") return around(shape.radius! * Math.sin(Math.PI * v), shape.radius! * Math.cos(Math.PI * v));
  const corner = Math.floor(u * 8) % 8;
  return new Vector3((corner & 1) * shape.size![0], ((corner >> 1) & 1) * shape.size![1], ((corner >> 2) & 1) * shape.size![2]);
}

test("manifold and three agree with the fixture volumes", () => {
  for (const { name, shape, volume } of fixture.volumes) {
    if (shape.kind === "box") expect(box(shape).volume(), name).toBeCloseTo(volume, 9);
    else expect(Math.abs(Solid.sphere(shape.radius!, 512).volume() / volume - 1), name).toBeLessThan(1e-3);
  }
});

test("dense three.js sampling reaches the fixture bounds", () => {
  for (const { name, shape, min, max } of fixture.bounds) {
    const matrix = placement(shape);
    const bounds = new Box3();
    for (let i = 0; i < 720; i++) for (let j = 0; j <= 720; j++) bounds.expandByPoint(surface(shape, i / 720, j / 720).applyMatrix4(matrix));
    expect(bounds.min.distanceTo(new Vector3().fromArray(min)), name).toBeLessThan(1e-3);
    expect(bounds.max.distanceTo(new Vector3().fromArray(max)), name).toBeLessThan(1e-3);
  }
});

test("manifold and three agree with the exact distances", () => {
  for (const { name, a, b, distance } of fixture.distances) {
    let measured: number;
    if (a.kind === "box" && b.kind === "box") measured = box(a).minGap(box(b), 100);
    else if (a.kind === "sphere" && b.kind === "sphere") measured = Math.max(0, ball(a).center.distanceTo(ball(b).center) - a.radius! - b.radius!);
    else {
      const [block, probe] = a.kind === "box" ? [a, b] : [b, a];
      const low = new Vector3().fromArray(block.translate);
      const region = new Box3(low, low.clone().add(new Vector3().fromArray(block.size!)));
      measured = Math.max(0, region.distanceToPoint(ball(probe).center) - probe.radius!);
    }
    expect(measured, name).toBeCloseTo(distance, 9);
  }
});

function faceted(shape: Shape): Manifold {
  const { CrossSection } = wasm;
  const solid =
    shape.kind === "box" ? Solid.cube(shape.size as [number, number, number])
    : shape.kind === "sphere" ? Solid.sphere(shape.radius!, 128)
    : shape.kind === "cylinder" ? Solid.cylinder(shape.height!, shape.radius!, shape.radius!, 128)
    : shape.kind === "cone" ? Solid.cylinder(shape.height!, shape.radius!, 0, 128)
    : Solid.revolve(CrossSection.circle(shape.minor!, 64).translate([shape.major!, 0]), 128);
  return solid.rotate(shape.rotate as [number, number, number]).translate(shape.translate as [number, number, number]);
}

test("manifold meshes confirm the curved distances within their faceting error", () => {
  const facetError = 2 * 3.5 * (1 - Math.cos(Math.PI / 64));
  for (const { name, a, b, distance } of fixture.curved) expect(Math.abs(faceted(a).minGap(faceted(b), distance + 0.1) - distance), name).toBeLessThan(facetError);
});

test("three.js meshes wound inward confirm the inside-out magnitudes and centroids", () => {
  for (const { name, shape, volume, centroid } of fixture.insideOut) {
    const geometry = shape.kind === "box"
      ? new BoxGeometry(...(shape.size as [number, number, number])).translate(shape.size![0] / 2, shape.size![1] / 2, shape.size![2] / 2)
      : shape.kind === "sphere"
        ? new SphereGeometry(shape.radius, 256, 128)
        : new CylinderGeometry(shape.radius, shape.radius, shape.height, 512).rotateX(Math.PI / 2).translate(0, 0, shape.height! / 2);
    const mesh = geometry.toNonIndexed();
    const position = mesh.getAttribute("position");
    let signed = 0;
    const moment = new Vector3();
    for (let i = 0; i < position.count; i += 3) {
      const [a, c, b] = [0, 1, 2].map((corner) => new Vector3().fromBufferAttribute(position, i + corner));
      const tetrahedron = a.dot(b.clone().cross(c)) / 6;
      signed += tetrahedron;
      moment.addScaledVector(a.add(b).add(c), tetrahedron / 4);
    }
    expect(signed, name).toBeLessThan(0);
    expect(Math.abs(Math.abs(signed) / volume - 1), name).toBeLessThan(1e-3);
    expect(moment.divideScalar(signed).distanceTo(new Vector3().fromArray(centroid)), name).toBeLessThan(1e-3);
    geometry.dispose();
    mesh.dispose();
  }
});
