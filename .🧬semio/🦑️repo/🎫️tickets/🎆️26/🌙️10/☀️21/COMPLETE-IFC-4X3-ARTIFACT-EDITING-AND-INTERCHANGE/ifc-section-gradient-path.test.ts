/** 📐 Follows the official gradient from native horizontal and vertical STEP segments. */
import assert from "node:assert/strict";
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import "./ifc-section-gradient-path-preload.ts";
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {IfcGeometryGraph}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const {runIfcIoSteps}=await import(pathToFileURL(resolve(root,"🚪️io/control.ts")).href);
const {gradientPathSteps}=await import(pathToFileURL(resolve(root,"🚪️io/geometry/gradient-path.ts")).href);
const original=await Bun.file(resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc")).text();
const precision=0.0001;

async function gradient(value=original,limit=64){
  const graph=(await IfcGeometryGraph.capture(await parseIfc4x3Step(value))).artifact!;
  const directrix=graph.lookup(79n)!;
  return runIfcIoSteps(gradientPathSteps(graph,directrix,precision,limit),{},"gradient-test");
}

test("official 3D length stations locate the authored native gradient frame",async()=>{
  const path=await gradient();
  const first=path.at(300),last=path.at(600);
  expect(first.origin[0]).toBeCloseTo(300/Math.hypot(1,0.001),9);
  expect(first.origin[1]).toBe(0);
  expect(first.origin[2]).toBeCloseTo(150-first.origin[0]*0.001,9);
  expect(last.origin[0]).toBeCloseTo(598.6455298195514,9);
  expect(last.origin[1]).toBeCloseTo(-17.417223174389715,9);
  expect(last.origin[2]).toBeCloseTo(149.5444443394545,9);
  expect(Math.atan2(last.tangent[1],last.tangent[0])).toBeCloseTo(-0.24999951502137513,12);
  expect(path.length).toBeCloseTo(950.000277057236,8);
  for(const frame of [first,last]){
    expect(Math.hypot(...frame.tangent)).toBeCloseTo(1,13);
    expect(Math.hypot(...frame.up)).toBeCloseTo(1,13);
    expect(Math.hypot(...frame.left)).toBeCloseTo(1,13);
    expect(frame.up[2]).toBeGreaterThan(0);
    expect(frame.left[2]).toBe(0);
    const dot=(a:number[],b:number[])=>a.reduce((sum,n,i)=>sum+n*b[i]!,0);
    expect(dot(frame.tangent,frame.up)).toBeCloseTo(0,13);
    expect(dot(frame.tangent,frame.left)).toBeCloseTo(0,13);
  }
  expect(()=>path.at(-1)).toThrow();
  expect(()=>path.at(path.length+1)).toThrow();
});

test.each([
  ["a bent handoff","#72 = IFCCARTESIANPOINT((549.662851380011, -7.48795505445));","#72 = IFCCARTESIANPOINT((549.662851380011, -7.48));"],
  ["a signed negative vertical traversal","IFCLENGTHMEASURE(450.000218741065)","IFCLENGTHMEASURE(-450.000218741065)"],
  ["a malformed Cartesian parent","#68 = IFCCARTESIANPOINT((0., 0.));","#68 = IFCCARTESIANPOINT((1., 0.));"],
  ["a false first terminal","#54 = IFCCOMPOSITECURVE((#55, #63, #71, #1201), .U.);","#54 = IFCCOMPOSITECURVE((#1201, #55, #63, #71), .U.);"],
])("gradient path refuses %s",async(_kind,from,to)=>{
  assert.ok(original.includes(from));
  await expect(gradient(original.replace(from,to))).rejects.toThrow();
});
test("gradient path respects its original curve budget",async()=>{
  await expect(gradient(original,2)).rejects.toThrow();
});
