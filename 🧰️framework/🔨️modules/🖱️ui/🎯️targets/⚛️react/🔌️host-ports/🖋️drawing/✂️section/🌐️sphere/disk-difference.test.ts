import { expect, test } from "bun:test";
import { Matrix4, OrthographicCamera, Triangle, Vector3 } from "three";
import polygonClipping from "polygon-clipping";
import { sectionFrame, triangulateSectionLoops, type SectionSegment } from "../../../✂️section-cut/🟦️.ts";
import { Slices } from "../../⏱️slices/🟦️.ts";
import type { SectionView } from "../📐️conic/🟦️.ts";
import { diskDifference, diskDifferenceMultiple, diskDifferenceEnclosedUnion, diskDifferencePairUnion } from "./disk-difference.ts";
import fixture from "./disk-difference.json";
import multipleFixture from "./disk-difference-multiple.json";
import unionFixture from "./disk-difference-union.json";
import crossingUnionFixture from "./disk-difference-crossing-union.json";

const signedArea = (points: readonly (readonly number[])[]) => points.reduce((sum, p, i) => {
  const q = points[(i + 1) % points.length]!;
  return sum + p[0]! * q[1]! - p[1]! * q[0]!;
}, 0) / 2;
const area = (points: readonly (readonly number[])[]) => Math.abs(signedArea(points));

for (const row of fixture) test(`difference of ${row.radii.join("/")} disks at ${row.distance}`, async () => {
  const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  camera.position.z = 10;
  camera.updateMatrixWorld(true);
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const view = { width: 750, height: 750, slices: new Slices() } as SectionView;
  const stock = { center: new Vector3(), radius: row.radii[0]! };
  const tool = { center: new Vector3(row.distance, 0, 0), radius: row.radii[1]! };
  const result = await diskDifference(view, projection, stock, tool, new Vector3(0, 0, 1), 1e-8);
  if (row.ambiguous) {
    expect(result).toBeUndefined();
    return;
  }
  expect(result).toHaveLength(row.loops!);
  const referenceCircle = (center: Vector3, radius: number): [number, number][][] => [Array.from({ length: 720 }, (_, i) => {
    const t = i * Math.PI / 360;
    return [center.x + radius * Math.cos(t), center.y + radius * Math.sin(t)];
  })];
  const oracle = polygonClipping.difference(referenceCircle(stock.center, stock.radius), referenceCircle(tool.center, tool.radius));
  const measured = result!.reduce((sum, loop, index) => sum + area(loop) * (index ? -1 : 1), 0);
  const expected = oracle.reduce((sum, [outer, ...holes]) => sum + area(outer!) - holes.reduce((total, hole) => total + area(hole), 0), 0);
  expect(Math.abs(measured - expected)).toBeLessThan(0.01);
  for (const point of result!.flat()) {
    const p = new Vector3(...point);
    expect(Math.abs(p.z)).toBeLessThan(1e-8);
    expect(Math.min(Math.abs(p.distanceTo(stock.center) - stock.radius), Math.abs(p.distanceTo(tool.center) - tool.radius))).toBeLessThan(1e-8);
  }
});

for (const row of multipleFixture) test(`multiple disk difference ${JSON.stringify(row.tools)}`, async () => {
  const camera = new OrthographicCamera(-6, 6, 6, -6, 0.1, 100);
  camera.position.z = 10;
  camera.updateMatrixWorld(true);
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const view = { width: 1200, height: 1200, slices: new Slices() } as SectionView;
  const stock = { center: new Vector3(), radius: row.stock };
  const tools = row.tools.map(([x, y, radius]) => ({ center: new Vector3(x, y, 0), radius: radius! }));
  const result = await diskDifferenceMultiple(view, projection, stock, tools, new Vector3(0, 0, 1), 1e-8);
  if (row.ambiguous) { expect(result).toBeUndefined(); return; }
  expect(result).toHaveLength(row.loops!);
  const circle = ({ center, radius }: typeof stock): [number, number][][] => [Array.from({ length: 720 }, (_, i) => {
    const t = i * Math.PI / 360;
    return [center.x + radius * Math.cos(t), center.y + radius * Math.sin(t)];
  })];
  const oracle = polygonClipping.difference(circle(stock), ...tools.map(circle));
  const expected = oracle.reduce((sum, [outer, ...holes]) => sum + area(outer!) - holes.reduce((total, hole) => total + area(hole), 0), 0);
  const measured = result!.reduce((sum, loop, index) => sum + area(loop) * (index ? -1 : 1), 0);
  expect(Math.abs(measured - expected)).toBeLessThan(0.02);
  for (const point of result!.flat()) {
    const p = new Vector3(...point);
    expect(Math.abs(p.z)).toBeLessThan(1e-8);
    expect(Math.min(...[stock, ...tools].map(disk => Math.abs(p.distanceTo(disk.center) - disk.radius)))).toBeLessThan(1e-8);
  }
});

test("multiple disk difference yields and observes cancellation", async () => {
  const controller = new AbortController();
  const view = { width: 750, height: 750, slices: new Slices(controller.signal) } as SectionView;
  const tools = Array.from({ length: 4000 }, (_, i) => ({ center: new Vector3(100 + i * 3, 0, 0), radius: 1 }));
  setTimeout(() => controller.abort(), 0);
  await expect(diskDifferenceMultiple(view, new Matrix4(), { center: new Vector3(), radius: 2 }, tools, new Vector3(0, 0, 1), 1e-8)).rejects.toThrow();
});

for (const row of unionFixture) test(`enclosed union ${JSON.stringify(row.tools)}`, async () => {
  const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  camera.position.z = 10;
  camera.updateMatrixWorld(true);
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const view = { width: 1000, height: 1000, slices: new Slices() } as SectionView;
  const stock = { center: new Vector3(), radius: 3 };
  const tools = row.tools.map(([x, y, radius]) => ({ center: new Vector3(x, y, 0), radius: radius! }));
  const result = await diskDifferenceEnclosedUnion(view, projection, stock, tools, new Vector3(0, 0, 1), 1e-8);
  if (row.ambiguous) { expect(result).toBeUndefined(); return; }
  expect(result).toHaveLength(row.loops!);
  const circle = ({ center, radius }: typeof stock): [number, number][][] => [Array.from({ length: 720 }, (_, i) => {
    const t = i * Math.PI / 360;
    return [center.x + radius * Math.cos(t), center.y + radius * Math.sin(t)];
  })];
  const oracle = polygonClipping.difference(circle(stock), ...tools.map(circle));
  expect(oracle).toHaveLength(1);
  expect(oracle[0]).toHaveLength(row.loops!);
  const expected = oracle.reduce((sum, [outer, ...holes]) => sum + area(outer!) - holes.reduce((total, hole) => total + area(hole), 0), 0);
  const measured = result!.reduce((sum, loop, index) => sum + area(loop) * (index ? -1 : 1), 0);
  expect(Math.abs(measured - expected)).toBeLessThan(0.02);
  for (const point of result!.flat()) {
    const p = new Vector3(...point);
    expect(Math.abs(p.z)).toBeLessThan(1e-8);
    expect(Math.min(...[stock, ...tools].map(disk => Math.abs(p.distanceTo(disk.center) - disk.radius)))).toBeLessThan(1e-8);
  }
});

for (const row of crossingUnionFixture) test(`two cutter sections ${JSON.stringify(row.tools)}`, async () => {
  const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  camera.position.z = 10;
  camera.updateMatrixWorld(true);
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const view = { width: 1000, height: 1000, slices: new Slices() } as SectionView;
  const stock = { center: new Vector3(), radius: row.stock };
  const [first, second] = row.tools.map(([x, y, radius]) => ({ center: new Vector3(x, y, 0), radius: radius! }));
  const tools = [first!, second!] as const;
  const result = await diskDifferencePairUnion(view, projection, stock, tools, new Vector3(0, 0, 1), 1e-8);
  if (row.ambiguous) { expect(result).toBeUndefined(); return; }
  expect(result).toHaveLength(row.loops!);
  const circle = ({ center, radius }: typeof stock): [number, number][][] => [Array.from({ length: 720 }, (_, i) => {
    const t = i * Math.PI / 360;
    return [center.x + radius * Math.cos(t), center.y + radius * Math.sin(t)];
  })];
  const oracle = polygonClipping.difference(circle(stock), ...tools.map(circle))
    .filter(([outer]) => outer && area(outer) > 1e-10);
  const components = row.components ?? (row.loops ? 1 : 0);
  expect(oracle).toHaveLength(components);
  expect(oracle.reduce((sum, region) => sum + region.length, 0)).toBe(row.loops!);
  expect(result!.filter(loop => signedArea(loop) > 0)).toHaveLength(components);
  if (row.joins !== undefined) expect(result!.flat().filter(point => {
    const p = new Vector3(...point);
    return [stock, ...tools].filter(disk => Math.abs(p.distanceTo(disk.center) - disk.radius) < 1e-8).length > 1;
  })).toHaveLength(row.joins);
  const expected = oracle.reduce((sum, [outer, ...holes]) => sum + area(outer!) - holes.reduce((total, hole) => total + area(hole), 0), 0);
  const measured = result!.reduce((sum, loop) => sum + signedArea(loop), 0);
  const edges = result!.flatMap(loop => loop.map((point, index): SectionSegment => [point, loop[(index + 1) % loop.length]!]));
  const plane = sectionFrame({ origin: [0, 0, 0], normal: [0, 0, 1] });
  const triangles = await view.slices.drain(triangulateSectionLoops(plane, 1e-8, edges));
  const filled = triangles.reduce((sum, [a, b, c]) => sum + new Triangle(new Vector3(...a), new Vector3(...b), new Vector3(...c)).getArea(), 0);
  expect(Math.abs(filled - expected)).toBeLessThan(0.02);
  expect(Math.abs(measured - expected)).toBeLessThan(0.02);
  for (const point of result!.flat()) {
    const p = new Vector3(...point);
    expect(Math.abs(p.z)).toBeLessThan(1e-8);
    expect(Math.min(...[stock, ...tools].map(disk => Math.abs(p.distanceTo(disk.center) - disk.radius)))).toBeLessThan(1e-8);
  }
});
