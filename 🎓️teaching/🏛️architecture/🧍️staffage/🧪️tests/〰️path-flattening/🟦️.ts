/** 〰️ SVG path flattening against analytic curves from three.js (also the oracle of the endpoints and the length).
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/〰️path-flattening/🔣️.json — the vectors
 * @see https://threejs.org/docs/#api/en/extras/curves/CubicBezierCurve
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CubicBezierCurve, EllipseCurve, QuadraticBezierCurve, Vector2 } from "three";
import type { Curve } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { FLATTEN_TOLERANCE_M, flattenPath } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type Analytic = { type: string; points?: number[][]; cx?: number; cy?: number; rx?: number; ry?: number; rotationDeg?: number; fromDeg?: number; toDeg?: number };
const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/〰️path-flattening/🔣️.json", import.meta.url), "utf8"));

function curveOf(a: Analytic): Curve<Vector2> {
  const v = (p: number[]) => new Vector2(p[0], p[1]);
  if (a.type === "cubic") return new CubicBezierCurve(v(a.points![0]!), v(a.points![1]!), v(a.points![2]!), v(a.points![3]!));
  if (a.type === "quadratic") return new QuadraticBezierCurve(v(a.points![0]!), v(a.points![1]!), v(a.points![2]!));
  const rad = (d: number) => (d * Math.PI) / 180;
  return new EllipseCurve(a.cx!, a.cy!, a.rx!, a.ry!, rad(a.fromDeg!), rad(a.toDeg!), a.toDeg! < a.fromDeg!, rad(a.rotationDeg!));
}

function distanceToPolyline(p: { x: number; y: number }, line: readonly { x: number; y: number }[]): number {
  let best = Infinity;
  for (let i = 1; i < line.length; i++) {
    const a = line[i - 1]!, b = line[i]!;
    const dx = b.x - a.x, dy = b.y - a.y;
    const len2 = dx * dx + dy * dy;
    const t = len2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2));
    best = Math.min(best, Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy)));
  }
  return best;
}

const round9 = (value: number): number => Math.round(value * 1e9) / 1e9 + 0;
const centimetres = (metres: number): number => Math.round(metres * 100) / 100;
const point = (p: { x: number; y: number }): number[] => [round9(p.x), round9(p.y)];
const referencesOf = (c: { analytic: Analytic; second?: Analytic }): Curve<Vector2>[] => [curveOf(c.analytic), ...(c.second ? [curveOf(c.second)] : [])];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "curves-within-tolerance": {
      subject: () => ({
        projection: fixture.curves.map((c: { name: string; d: string; analytic: Analytic; second?: Analytic }) => {
          const ring = flattenPath(c.d).rings[0]!;
          const references = referencesOf(c);
          for (const curve of references) {
            for (let i = 0; i <= 2000; i++) {
              const q = curve.getPoint(i / 2000);
              assert.ok(distanceToPolyline({ x: q.x, y: q.y }, ring) <= fixture.toleranceM, `${c.name}: reference point ${i}`);
            }
          }
          const dense = references.map((curve) => Array.from({ length: 8001 }, (_, i) => curve.getPoint(i / 8000)));
          for (const p of ring) assert.ok(Math.min(...dense.map((line) => distanceToPolyline(p, line))) <= 1e-6, `${c.name}: flattened point on the curve`);
          assert.ok(ring.length > 3);
          let length = 0;
          for (let i = 1; i < ring.length; i++) length += Math.hypot(ring[i]!.x - ring[i - 1]!.x, ring[i]!.y - ring[i - 1]!.y);
          return { name: c.name, start: point(ring[0]!), end: point(ring[ring.length - 1]!), lengthM: centimetres(length) };
        }),
      }),
      oracle: () => ({
        projection: fixture.curves.map((c: { name: string; analytic: Analytic; second?: Analytic }) => {
          const references = referencesOf(c);
          return { name: c.name, start: point(references[0]!.getPoint(0)), end: point(references[references.length - 1]!.getPoint(1)), lengthM: centimetres(references.reduce((sum, curve) => sum + curve.getLength(), 0)) };
        }),
      }),
    },
    "tolerance-constant": {
      subject: () => {
        assert.equal(FLATTEN_TOLERANCE_M, fixture.toleranceM);
        return { projection: { toleranceM: FLATTEN_TOLERANCE_M } };
      },
      oracle: () => ({ projection: { toleranceM: fixture.toleranceM } }),
    },
    "exact-vertices": {
      subject: () => ({
        projection: fixture.polylines.map((c: { name: string; d: string; rings: number[][][]; closed: boolean }) => {
          const flat = flattenPath(c.d);
          assert.deepEqual(flat.rings.map((ring) => ring.map((p) => [p.x, p.y])), c.rings);
          assert.equal(flat.closed, c.closed);
          return { name: c.name, rings: flat.rings.map((ring) => ring.map((p) => [p.x, p.y])), closed: flat.closed };
        }),
      }),
      oracle: () => ({ projection: fixture.polylines.map((c: { name: string; rings: number[][][]; closed: boolean }) => ({ name: c.name, rings: c.rings, closed: c.closed })) }),
    },
    "invalid-rejected": {
      subject: () => ({
        projection: fixture.invalid.map((d: string) => {
          assert.throws(() => flattenPath(d), /invalid path data/);
          return { d, rejected: true };
        }),
      }),
      oracle: () => ({ projection: fixture.invalid.map((d: string) => ({ d, rejected: true })) }),
    },
  },
});
