/** 🔍️ Third-party oracle of the evaluation, section and contact fixture, computed with three. */
import { expect, test } from "bun:test";
import { ArcCurve, Box3, CubicBezierCurve3, CylinderGeometry, Line3, Plane, Sphere, TorusGeometry, Vector3 } from "three";
import fixture from "./🧫️fixtures/🔣️evaluation-and-sections.json";

const vector = (xyz: number[]) => new Vector3().fromArray(xyz);
const near = (actual: Vector3, expected: number[]) => expect(actual.distanceTo(vector(expected))).toBeLessThan(fixture.tolerance);
const planeOf = (row: { origin: number[]; normal: number[] }) => new Plane().setFromNormalAndCoplanarPoint(vector(row.normal).normalize(), vector(row.origin));

test("unit tangents equal three's curve tangents", () => {
  for (const row of fixture.tangents) near(new Line3(vector(row.start), vector(row.end)).delta(new Vector3()).normalize(), row.tangent);
  const { radius, start, end, inside, outside } = fixture.arc;
  const arc = new ArcCurve(0, 0, radius, start, end);
  for (const angle of inside) {
    const tangent = arc.getTangent((angle - start) / (end - start));
    expect(Math.abs(Math.hypot(tangent.x, tangent.y) - 1)).toBeLessThan(fixture.tolerance);
  }
  for (const [requested, used] of outside) {
    expect(Math.min(Math.max(requested, start), end)).toBe(used);
    const point = arc.getPoint((used - start) / (end - start));
    near(new Vector3(point.x, point.y, 0), [radius * Math.cos(used), radius * Math.sin(used), 0]);
  }
});

test("the one-sided tangent at a cusp is the limit of three's chords ahead", () => {
  const { controls, parameter, tangent, tolerance, point } = fixture.cusp;
  const [a, b, c, d] = controls.map(vector);
  const curve = new CubicBezierCurve3(a, b, c, d);
  const chord = curve.getPoint(parameter + 1e-6).sub(curve.getPoint(parameter)).normalize();
  expect(chord.distanceTo(vector(tangent))).toBeLessThan(tolerance);
  expect(new Set(point.map(String)).size).toBe(1);
});

/** 📐️ Signed heights of a solid: exact for spheres and boxes, from a fine three mesh with vertices on the extremes otherwise. */
function heights(solid: { sphere?: number; cylinder?: number[]; torus?: number[]; box?: number[] }, plane: Plane): [number, number] {
  if (solid.sphere !== undefined) {
    const sphere = new Sphere(new Vector3(), solid.sphere);
    const centre = plane.distanceToPoint(sphere.center);
    return [centre - sphere.radius, centre + sphere.radius];
  }
  if (solid.box) {
    const box = new Box3(new Vector3(), vector(solid.box));
    const corners = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => new Vector3(i & 1 ? box.max.x : box.min.x, i & 2 ? box.max.y : box.min.y, i & 4 ? box.max.z : box.min.z));
    const values = corners.map((corner) => plane.distanceToPoint(corner));
    return [Math.min(...values), Math.max(...values)];
  }
  const geometry = solid.cylinder
    ? new CylinderGeometry(solid.cylinder[0], solid.cylinder[0], solid.cylinder[1], 720).rotateX(Math.PI / 2).translate(0, 0, solid.cylinder[1] / 2)
    : new TorusGeometry(solid.torus![0], solid.torus![1], 720, 720);
  const position = geometry.getAttribute("position");
  let low = Infinity;
  let high = -Infinity;
  for (let i = 0; i < position.count; i++) {
    const value = plane.distanceToPoint(new Vector3().fromBufferAttribute(position, i));
    low = Math.min(low, value);
    high = Math.max(high, value);
  }
  geometry.dispose();
  return [low, high];
}

test("a section is empty exactly when the plane does not straddle the solid", () => {
  const slack = 1e-5;
  for (const row of fixture.sections) {
    const [low, high] = heights(row.solid, planeOf(row));
    expect(low >= -slack || high <= slack).toBe(row.empty);
  }
});

test("contacts and plane pairs agree with three", () => {
  const { a, b, point, parameterA, parameterB } = fixture.lineContact;
  near(new Line3(vector(a[0]), vector(a[1])).at(parameterA, new Vector3()), point);
  near(new Line3(vector(b[0]), vector(b[1])).at(parameterB, new Vector3()), point);
  const contact = fixture.planeContact;
  const line = new Line3(vector(contact.line[0]), vector(contact.line[1]));
  const hit = planeOf(contact).intersectLine(line, new Vector3())!;
  near(hit, contact.point);
  expect(Math.abs(line.closestPointToPointParameter(hit, false) - contact.parameter)).toBeLessThan(fixture.tolerance);
  for (const row of fixture.planePairs) expect(planeOf(row.a).normal.clone().cross(planeOf(row.b).normal).length() === 0).toBe(row.disjoint);
});
