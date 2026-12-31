import { expect, test } from "bun:test";
import { CubicBezierCurve, EllipseCurve, QuadraticBezierCurve, Vector2 } from "three";
import { includePathExtremaV1 } from "./🟦️.ts";
import type { PathSegment, Vec2 } from "../../📐️drawing-contract/🟦️.ts";
import cases from "./cases.json";

for (const fixture of cases) test(fixture.name, () => {
  const vec = (point: number[]) => new Vector2(...point as [number, number]);
  const curve = fixture.kind === "quad" ? new QuadraticBezierCurve(vec(fixture.start),vec(fixture.ctrl!),vec(fixture.end)) : fixture.kind === "cubic" ? new CubicBezierCurve(vec(fixture.start),vec(fixture.ctrl1!),vec(fixture.ctrl2!),vec(fixture.end)) : new EllipseCurve(0,0,1,1,Math.PI,2*Math.PI,false);
  const segment = fixture.kind === "quad" ? { kind: "quad", ctrl: fixture.ctrl, to: fixture.end } : fixture.kind === "cubic" ? { kind: "cubic", ctrl1: fixture.ctrl1, ctrl2: fixture.ctrl2, to: fixture.end } : { kind: "arc", rx: 1, ry: 1, rotation: 0, largeArc: false, sweep: true, to: fixture.end };
  const matrix = fixture.transform as [number,number,number,number,number,number];
  const actual = [Infinity,Infinity,-Infinity,-Infinity], sampled = [...actual];
  const add = (box: number[], x: number, y: number) => { box[0]=Math.min(box[0]!,x); box[1]=Math.min(box[1]!,y); box[2]=Math.max(box[2]!,x); box[3]=Math.max(box[3]!,y); };
  includePathExtremaV1([{ kind: "move", to: fixture.start as Vec2 },segment as PathSegment],matrix,(x,y)=>add(actual,x,y));
  for (const point of curve.getPoints(20000)) add(sampled,matrix[0]*point.x+matrix[2]*point.y+matrix[4],matrix[1]*point.x+matrix[3]*point.y+matrix[5]);
  for (let i=0;i<4;i++) expect(Math.abs(actual[i]!-sampled[i]!)).toBeLessThan(1e-6);
});
