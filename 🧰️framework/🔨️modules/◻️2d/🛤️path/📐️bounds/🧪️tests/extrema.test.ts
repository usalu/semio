import { expect, test } from "bun:test";
import { includePathExtremaV1 } from "../🟦️.ts";
import { Box2, Vector2 } from "three";

test("transformed cubic extrema agree with a dense Three.js box", () => {
  const segments = [{kind:"move",to:[0,0]}, {kind:"cubic",ctrl1:[1,8],ctrl2:[7,-4],to:[10,0]}] as const;
  const transform = [2,1,-1,3,4,-2] as const;
  const actual = new Box2();
  includePathExtremaV1(segments, transform, (x,y) => actual.expandByPoint(new Vector2(x,y)));
  const oracle = new Box2();
  for(let i=0;i<=100000;i++) {const t=i/100000,u=1-t,x=3*u*u*t+21*u*t*t+10*t*t*t,y=24*u*u*t-12*u*t*t;oracle.expandByPoint(new Vector2(2*x-y+4,x+3*y-2));}
  for (const [a,b] of [[actual.min.x,oracle.min.x],[actual.min.y,oracle.min.y],[actual.max.x,oracle.max.x],[actual.max.y,oracle.max.y]]) expect(Math.abs(a!-b!)).toBeLessThan(1e-7);
});

test("a swept semicircle includes its interior apex", () => {
  const actual = new Box2();
  includePathExtremaV1([{kind:"move",to:[-1,0]},{kind:"arc",rx:1,ry:1,rotation:0,largeArc:false,sweep:true,to:[1,0]}], [1,0,0,1,0,0], (x,y)=>actual.expandByPoint(new Vector2(x,y)));
  expect(actual.min.x).toBeCloseTo(-1); expect(actual.max.x).toBeCloseTo(1); expect(actual.min.y).toBeCloseTo(-1); expect(actual.max.y).toBeCloseTo(0);
});
