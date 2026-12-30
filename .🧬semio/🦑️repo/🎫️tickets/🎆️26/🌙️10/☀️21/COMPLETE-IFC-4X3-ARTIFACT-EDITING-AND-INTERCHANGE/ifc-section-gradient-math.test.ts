/** 📐 Checks the official source's handoffs with an independent Decimal Fresnel series. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Decimal from "decimal.js";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {planarPose,type PlanarPoint} from "./ifc-section-gradient-math-candidate.ts";
import vector from "./ifc-section-gradient-math.json";

const component=(point:number[]):PlanarPoint=>[point[0]!,point[1]!];
const close=(actual:PlanarPoint,expected:number[],accuracy:number)=>{
  expect(Math.hypot(actual[0]-expected[0]!,actual[1]-expected[1]!)).toBeLessThan(accuracy);
};

test("the native clockwise clothoid hits the next authored station and tangent",async()=>{
  const geometry=await Bun.file(resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc")).text();
  expect(createHash("sha256").update(geometry).digest("hex")).toBe(vector.source);
  expect(geometry).toContain("#67 = IFCCLOTHOID(#70, "+vector.clothoid.constant+");");
  const {constant,origin,direction,length,nextOrigin,nextDirection}=vector.clothoid;
  const result=planarPose({kind:"clothoid",constant},component(origin),component(direction),length)!;
  close(result.position,nextOrigin,1e-10);
  close(result.tangent,nextDirection,1e-13);
  expect(result.curvature).toBeCloseTo(-1/500,14);
  const decimal=Decimal.clone({precision:55});
  const phase=new decimal(Math.sign(constant)*length*length).div(new decimal(constant).pow(2).times(2));
  let real=new decimal(0),imaginary=new decimal(0);
  let factorial=new decimal(1);
  for(let n=0;n<40;n++){
    if(n>0)factorial=factorial.times(n);
    const value=phase.pow(n).div(factorial).div(2*n+1);
    if(n%2)imaginary=imaginary.plus(value.times(n%4===1?1:-1));
    else real=real.plus(value.times(n%4===0?1:-1));
  }
  close(result.position,[real.times(length).plus(origin[0]!).toNumber(),imaginary.times(length).plus(origin[1]!).toNumber()],1e-11);
});

test("the signed circular length meets the official terminal with continuous tangent",()=>{
  const {origin,direction}=vector.clothoid;
  const {radius,sense,length,nextOrigin,nextDirection}=vector.circle;
  const start=planarPose({kind:"clothoid",constant:vector.clothoid.constant},component(origin),component(direction),vector.clothoid.length)!;
  const result=planarPose({kind:"circle",radius,sense:sense as -1},start.position,start.tangent,length)!;
  close(result.position,nextOrigin,1e-9);
  close(result.tangent,nextDirection,2e-11);
  expect(result.curvature).toBeCloseTo(-1/500,14);
});

test("line pose retains authored direction and position and unsupported ranges refuse",()=>{
  const line=planarPose({kind:"line"},[7,9],[3,4],10)!;
  expect(line.position).toEqual([13,17]);
  expect(line.tangent).toEqual([0.6,0.8]);
  expect(line.curvature).toBe(0);
  expect(planarPose({kind:"clothoid",constant:1},[0,0],[1,0],3)).toBeUndefined();
  expect(planarPose({kind:"circle",radius:0,sense:1},[0,0],[1,0],10)).toBeUndefined();
  expect(planarPose({kind:"line"},[0,0],[1,0],-1)).toBeUndefined();
  expect(planarPose({kind:"line"},[0,0],[0,0],1)).toBeUndefined();
});
