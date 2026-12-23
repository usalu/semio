/** 🔬️ three.js reproduces the analytic fixture of the primitive and curve constructors, including the quintic helix spline. */
import { expect, test } from "bun:test";
import { EllipseCurve, LineCurve3, Plane, QuadraticBezierCurve3, Triangle, Vector3, Vector4 } from "three";
import { NURBSCurve } from "three/addons/curves/NURBSCurve.js";
import fixture from "../🧫️fixtures/🔣️.json";

const vector = (value: number[]) => new Vector3().fromArray(value);

for (const row of fixture.helices) {
  test(`three.js reproduces the ${row.name}`, () => {
    const axis = vector(row.axis).normalize();
    const radial = vector(row.radial);
    const sweep = row.turns * 2 * Math.PI;
    const jet = (angle: number) => {
      const spoke = radial.clone().applyAxisAngle(axis, angle).multiplyScalar(row.radius);
      const rise = row.pitch / (2 * Math.PI);
      return {
        position: vector(row.origin).add(spoke).addScaledVector(axis, rise * angle),
        velocity: axis.clone().cross(spoke).addScaledVector(axis, rise),
        acceleration: spoke.clone().negate(),
      };
    };
    expect(Math.ceil(Math.abs(sweep) / Math.min(Math.PI / 2, (46080 * fixture.tolerance / row.radius) ** (1 / 6)))).toBe(row.spans);
    const step = sweep / row.spans;
    const controls = [jet(0).position];
    const knots = [0, 0, 0, 0, 0, 0];
    for (let index = 0; index < row.spans; index++) {
      const a = jet(step * index);
      const b = jet(step * (index + 1));
      controls.push(
        a.position.clone().addScaledVector(a.velocity, step / 5),
        a.position.clone().addScaledVector(a.velocity, (2 * step) / 5).addScaledVector(a.acceleration, (step * step) / 20),
        b.position.clone().addScaledVector(b.velocity, (-2 * step) / 5).addScaledVector(b.acceleration, (step * step) / 20),
        b.position.clone().addScaledVector(b.velocity, -step / 5),
        b.position,
      );
      for (let copy = 0; copy < (index + 1 === row.spans ? 6 : 5); copy++) knots.push(Math.abs(step) * (index + 1));
    }
    const spline = new NURBSCurve(5, knots, controls.map(({ x, y, z }) => new Vector4(x, y, z, 1)));
    for (const [fraction, expected] of row.samples as [number, number[]][]) {
      expect(jet(sweep * fraction).position.distanceTo(vector(expected))).toBeLessThan(1e-9);
      expect(spline.getPoint(fraction).distanceTo(vector(expected))).toBeLessThanOrEqual(fixture.tolerance);
    }
    let worst = 0;
    for (let index = 0; index <= 4000; index++) worst = Math.max(worst, spline.getPoint(index / 4000).distanceTo(jet((sweep * index) / 4000).position));
    expect(worst).toBeLessThanOrEqual(fixture.tolerance);
    expect(row.length).toBeCloseTo(Math.abs(sweep) * Math.hypot(row.radius, row.pitch / (2 * Math.PI)), 9);
  });
}

test("three.js measures the planar face areas", () => {
  for (const row of fixture.faces) {
    const corners = row.points.map(vector);
    const area = new Vector3();
    for (let index = 0; index < corners.length; index++) area.add(corners[index]!.clone().cross(corners[(index + 1) % corners.length]!));
    expect(area.length() / 2).toBeCloseTo(row.area, 9);
  }
});

test("three.js confirms the degenerate planar faces", () => {
  const inputs = (code: string) => fixture.refusals.find((row) => row.code === code)!.inputs.points!.map(vector);
  const [a, b, c, d] = inputs("surface.face-not-planar");
  expect(Math.abs(new Plane().setFromCoplanarPoints(a!, b!, c!).distanceToPoint(d!))).toBeGreaterThan(1e-3);
  const [p, q, r] = inputs("surface.face-degenerate");
  expect(q!.clone().sub(p!).cross(r!.clone().sub(p!)).length()).toBe(0);
});

for (const row of fixture.interpolations) {
  test(`three.js reproduces the interpolation through ${row.name}`, () => {
    const through = row.points.map(vector).filter((point, index, all) => index === 0 || point.distanceTo(all[index - 1]!) > 1e-7);
    expect(row.points.length - through.length).toBe(row.merged);
    expect(Math.min(row.degree, through.length - 1)).toBe(row.usedDegree);
    const curve =
      through.length === 2
        ? new LineCurve3(through[0]!, through[1]!)
        : new QuadraticBezierCurve3(through[0]!, through[1]!.clone().multiplyScalar(2).addScaledVector(through[0]!, -0.5).addScaledVector(through[2]!, -0.5), through[2]!);
    for (const [fraction, expected] of row.samples as [number, number[]][]) expect(curve.getPoint(fraction).distanceTo(vector(expected))).toBeLessThan(fixture.tolerance);
  });
}

for (const row of fixture.adjustments.filter((row) => row.operator === "planarFace")) {
  test(`three.js measures the adjusted face of the ${row.name}`, () => {
    const corners = row.inputs.points!.map(vector);
    const [a, b, c, d] = corners as [Vector3, Vector3, Vector3, Vector3];
    const normal = new Vector3();
    for (let index = 0; index < 4; index++) normal.add(corners[index]!.clone().cross(corners[(index + 1) % 4]!));
    const centre = corners.reduce((sum, corner) => sum.add(corner), new Vector3()).divideScalar(4);
    const plane = new Plane().setFromNormalAndCoplanarPoint(normal.normalize(), centre);
    expect(Math.max(...corners.map((corner) => Math.abs(plane.distanceToPoint(corner))))).toBeCloseTo(row.deviation!, 9);
    const at = (u: number, v: number) => a.clone().lerp(b, u).lerp(d.clone().lerp(c, u), v);
    const cells = 200;
    let area = 0;
    for (let i = 0; i < cells; i++)
      for (let j = 0; j < cells; j++) {
        const [p, q, r, s] = [at(i / cells, j / cells), at((i + 1) / cells, j / cells), at((i + 1) / cells, (j + 1) / cells), at(i / cells, (j + 1) / cells)];
        area += new Triangle(p, q, r).getArea() + new Triangle(p, r, s).getArea();
      }
    expect(Math.abs(area - row.area!)).toBeLessThan(1e-4);
  });
}

for (const row of fixture.adjustments.filter((row) => row.operator === "polyline" || row.operator === "smooth")) {
  test(`three.js measures the ${row.name}`, () => {
    const through = row.inputs.points!.map(vector).filter((point, index, all) => index === 0 || point.distanceTo(all[index - 1]!) > 1e-7);
    const length = through.slice(1).reduce((sum, point, index) => sum + new LineCurve3(through[index]!, point).getLength(), 0);
    expect(length).toBeCloseTo(row.length!, 7);
  });
}

for (const row of fixture.adjustments.filter((row) => row.operator === "polygon")) {
  test(`three.js measures the ${row.name}`, () => {
    const corners = new EllipseCurve(0, 0, row.inputs.radius!, row.inputs.radius!).getPoints(row.usedSides!);
    expect(corners.slice(1).reduce((sum, corner, index) => sum + corner.distanceTo(corners[index]!), 0)).toBeCloseTo(row.length!, 7);
  });
}

for (const row of fixture.adjustments.filter((row) => row.operator === "helix")) {
  test(`three.js measures the ${row.name}`, () => {
    expect(new EllipseCurve(0, 0, row.inputs.radius!, row.inputs.radius!).getLength()).toBeCloseTo(row.length!, 3);
  });
}

test("three.js places the samples of the coarse helix and confirms its tolerance", () => {
  const row = fixture.coarseHelix;
  const sweep = row.turns * 2 * Math.PI;
  expect(row.radius * (sweep / row.spans) ** 6 / 46080).toBeCloseTo(row.tolerance, 15);
  for (const [fraction, expected] of row.samples as [number, number[]][]) {
    const at = new Vector3(0, row.radius, 0).applyAxisAngle(new Vector3(0, 0, 1), sweep * fraction);
    expect(at.setZ(row.pitch * row.turns * fraction).distanceTo(vector(expected))).toBeLessThan(1e-9);
  }
});
