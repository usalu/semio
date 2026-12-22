import { expect, test } from "bun:test";
import { EllipseCurve, Vector4 } from "three";
import { NURBSCurve } from "three/examples/jsm/curves/NURBSCurve.js";
import { decodePayload, evaluate, Sampler, type TrimmedCurve } from "../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";
import Ajv from "ajv";
import fixtures from "./🔣️.json";
import schema from "../🔣️.json";

test("shared curve vectors and Three.js oracles", () => {
  for (const entry of fixtures.cases) {
    const curve = entry as TrimmedCurve & { parameter: number; expected: number[] };
    const actual = evaluate(curve, curve.parameter)!;
    entry.expected.forEach((v, i) => expect(actual[i]).toBeCloseTo(v, 12));
    if (curve.kind === "ellipse") {
      const p = new EllipseCurve(0, 0, 2, 1, 0, Math.PI).getPoint(0.5);
      expect(actual[0]).toBeCloseTo(-p.y, 12);
      expect(actual[1]).toBeCloseTo(p.x, 12);
    }
    if (curve.kind === "nurbs") {
      const points = curve.controlPoints.map((p, i) => new Vector4(...p, curve.weights[i]));
      const p = new NURBSCurve(curve.degree, curve.knots, points).getPoint(0.5);
      [p.x, p.y, p.z].forEach((v, i) => expect(actual[i]).toBeCloseTo(v, 12));
    }
  }
});

test("sampler emits ordered quarter-circle spans and fails its budget", () => {
  const curve = fixtures.cases[1] as TrimmedCurve;
  const sampler = new Sampler(curve, p => [p[0]*0.25, p[1]*0.25, p[2], p[3]], [100,100], 0.01, 1024);
  const segments = [];
  for (;;) { const step = sampler.step(); if (step.kind === "done") break; if (step.kind === "segment") segments.push(step.segment); if (step.kind === "fault") throw Error(step.reason); }
  expect(segments.length).toBeGreaterThan(2);
  expect(segments[0][0][1]).toBeCloseTo(2);
  expect(segments.at(-1)![1][1]).toBeCloseTo(-2);
  const limited = new Sampler(curve, p => [p[0]*0.25, p[1]*0.25, p[2], p[3]], [100,100], 1e-12, 1);
  let result = limited.step();
  while (result.kind === "pending") result = limited.step();
  expect(result.kind).toBe("fault");
});

test("payload validation rejects ambiguous or invalid source", () => {
  const encode = (x: unknown) => new TextEncoder().encode(JSON.stringify(x));
  const edge = { id: "edge", curve: fixtures.cases[0] };
  const valid = { version: 1, edges: [{ id: edge.id, curve: { kind: "line", origin: [0,0,0], direction: [1,0,0], range: [0,1] } }] };
  expect(decodePayload(encode(valid)).edges).toHaveLength(1);
  expect(() => decodePayload(encode({ ...valid, edges: [valid.edges[0], valid.edges[0]] }))).toThrow();
  expect(() => decodePayload(encode({ ...valid, edges: [edge] }))).toThrow();
  expect(() => decodePayload(new Uint8Array(262145))).toThrow();
  expect(() => decodePayload(encode({ ...valid, extra: true }))).toThrow();
});

test("lines survive a projector rejecting eye-plane points", () => {
  const line: TrimmedCurve = { kind: "line", origin: [0,0,-1], direction: [0,0,1], range: [0,2] };
  const sampler = new Sampler(line, () => [NaN,NaN,NaN,NaN], [100,100], 0.1, 1);
  expect(sampler.step()).toEqual({kind: "segment", segment: [[0,0,-1],[0,0,1]]});
  expect(sampler.step().kind).toBe("done");
});

test("curved sampling refuses unavailable projection", () => {
  const curve = fixtures.cases[1] as TrimmedCurve;
  const sampler = new Sampler(curve, () => [NaN,NaN,NaN,NaN], [100,100], 0.1, 100);
  let result = sampler.step();
  while (result.kind === "pending") result = sampler.step();
  expect(result.kind).toBe("fault");
});

 test("Bezier decomposition preserves rational curve and trimmed endpoints", async () => {
  const { decomposeSteps, split } = await import("../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🧮️hull.ts");
  const decompose = (curve: TrimmedCurve) => Array.from(decomposeSteps(curve)).filter((span): span is import("../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🧮️hull.ts").HPoint[] => span !== null);
  const curve = fixtures.cases[2] as TrimmedCurve;
  if (curve.kind !== "nurbs") throw Error("fixture");
  const spans = decompose({ ...curve, range: [0.2, 0.8] });
  expect(spans).toHaveLength(1);
  const point = (p: number[]) => p.slice(0, 3).map(x => x / p[3]);
  const first = point(spans[0][0]), last = point(spans[0].at(-1)!);
  evaluate(curve, 0.2)!.forEach((v, i) => expect(first[i]).toBeCloseTo(v, 12));
  evaluate(curve, 0.8)!.forEach((v, i) => expect(last[i]).toBeCloseTo(v, 12));
  const parts = split(spans[0], 0.5);
  evaluate(curve, 0.5)!.forEach((v, i) => expect(point(parts[0].at(-1)!)[i]).toBeCloseTo(v, 12));
 });

test("Bezier extraction spans interior knots in both directions", async () => {
  const { decomposeSteps, split } = await import("../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🧮️hull.ts");
  const decompose = (curve: TrimmedCurve) => Array.from(decomposeSteps(curve)).filter((span): span is import("../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🧮️hull.ts").HPoint[] => span !== null);
  const c: TrimmedCurve = { kind: "nurbs", degree: 2, controlPoints: [[0,0,0],[1,2,0],[2,-1,0],[3,2,0],[4,0,0]], weights: [1,2,1,1.5,1], knots: [0,0,0,0.3,0.7,1,1,1], range: [0.1,0.9] };
  const oracle = new NURBSCurve(c.degree, c.knots, c.controlPoints.map((p, i) => new Vector4(...p, c.weights[i])));
  const intervals = [0.1,0.3,0.7,0.9], spans = decompose(c);
  expect(spans).toHaveLength(3);
  spans.forEach((span, i) => {
    const h = split(span, 0.5)[0].at(-1)!, p = oracle.getPoint((intervals[i]+intervals[i+1])/2);
    [p.x,p.y,p.z].forEach((v,j) => expect(h[j]/h[3]).toBeCloseTo(v, 11));
  });
  const reversed = decompose({ ...c, range: [0.9,0.1] });
  expect(reversed[0][0]).toEqual(spans.at(-1)!.at(-1)!);
});

test("hull rejects outside arcs and yields clippable spans across the viewport", () => {
  const arc: TrimmedCurve = { kind: "ellipse", center: [3,0,0], majorAxis: [0.2,0,0], minorAxis: [0,0.2,0], range: [0,Math.PI] };
  const transform = (p: [number,number,number,number]) => p;
  const outside = new Sampler(arc, transform, [100,100], 0.1, 100);
  let step = outside.step(); while (step.kind === "pending") step = outside.step();
  expect(step.kind).toBe("done");
  const crossing = new Sampler({...arc, center: [1,0,0]}, transform, [100,100], 0.1, 100);
  const segments = [];
  for (let crossed = crossing.step(); crossed.kind !== "done"; crossed = crossing.step()) {
    if (crossed.kind === "fault") throw Error(crossed.reason);
    if (crossed.kind === "segment") segments.push(crossed.segment);
  }
  expect(segments.some(([a,b]) => a[0] <= 1 && b[0] <= 1)).toBe(true);
  expect(segments.some(([a,b]) => a[0] >= 1 && b[0] <= 1)).toBe(true);
});

test("rational hull bounds dense projected circle samples", () => {
  const curve: TrimmedCurve = {kind:"ellipse",center:[0,0,0],majorAxis:[1,0,0],minorAxis:[0,1,0],range:[0,Math.PI]};
  const sampler = new Sampler(curve, p => [p[0]*0.5,p[1]*0.5,p[2],p[3]], [100,100], 0.1, 10000);
  const segments: [number[],number[]][] = [];
  for (;;) { const step = sampler.step(); if (step.kind === "done") break; if (step.kind === "fault") throw Error(step.reason); if (step.kind === "segment") segments.push(step.segment); }
  for (let i=0;i<=1000;i++) {
    const angle=Math.PI*i/1000, p=[25*Math.cos(angle),25*Math.sin(angle)];
    const distance=Math.min(...segments.map(([a,b]) => { const x=a[0]*25,y=a[1]*25,dx=(b[0]-a[0])*25,dy=(b[1]-a[1])*25, t=Math.max(0,Math.min(1,((p[0]-x)*dx+(p[1]-y)*dy)/(dx*dx+dy*dy))); return Math.hypot(p[0]-x-t*dx,p[1]-y-t*dy); }));
    expect(distance).toBeLessThanOrEqual(0.100001);
  }
});

test("perspective depth of a screen-straight BRep curve matches the rational oracle", () => {
  const curve = fixtures.depth as TrimmedCurve;
  if (curve.kind !== "nurbs") throw Error("depth fixture requires NURBS");
  const oracle = new NURBSCurve(curve.degree, curve.knots, curve.controlPoints.map((p, i) => new Vector4(...p, curve.weights[i])));
  const sampler = new Sampler(curve, p => p, [120,80], 0.125, 16384);
  const segments: [number[], number[]][] = [];
  for (let step = sampler.step(); step.kind !== "done"; step = sampler.step()) {
    if (step.kind === "fault") throw Error(step.reason);
    if (step.kind === "segment") segments.push(step.segment);
  }
  expect(segments.length).toBeGreaterThan(1);
  let edge = 0;
  for (let index = 0; index <= 100; index++) {
    const point = oracle.getPoint(index / 100);
    while (edge + 1 < segments.length && segments[edge][1][0] < point.x) edge++;
    const [a, b] = segments[edge];
    const actualDepth = a[2] + (b[2] - a[2]) * (point.x - a[0]) / (b[0] - a[0]);
    expect(Math.abs(actualDepth - point.z)).toBeLessThan(2e-8);
  }
});

test("edge layers follow the shared vectors and the schema as Ajv reads it", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const entry of fixtures.layers) {
    const payload = { version: 1, edges: [entry.edge] };
    expect(validate(payload)).toBe(entry.valid);
    const decode = () => decodePayload(new TextEncoder().encode(JSON.stringify(payload)));
    if (entry.valid) expect(decode().edges[0]).toEqual(entry.edge as never);
    else expect(decode).toThrow();
  }
});
