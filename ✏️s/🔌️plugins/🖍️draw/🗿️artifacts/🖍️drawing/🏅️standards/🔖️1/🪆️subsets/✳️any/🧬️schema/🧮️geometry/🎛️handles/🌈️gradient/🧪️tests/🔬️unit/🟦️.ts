/** 🌈️ Gradient handle laws over the shared fixture, with three.js as the independent affine oracle. */
import {expect,test} from "bun:test";
import {Line3,Matrix3,Vector2,Vector3} from "three";
import {gradientDrag,gradientHandles,gradientHit,type Matrix,type Point} from "../../🟦️.ts";
import type {Fill} from "../../../../../🎨️fill/🖌️paint-model/🟦️.ts";
import strokePreview from "../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🧪️tests/🧫️fixtures/stroke-gradient-preview.json";
import cases from "../../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🌈️gradient-handles/🔣️.json";

test("the stroke preview fixture follows the world-space endpoint", () => {
  const stroke = strokePreview.stroke.paint as Fill;
  const matrix: Matrix = [2,0,0,1.5,12,4];
  const oracle = new Matrix3().set(2,0,12,0,1.5,4,0,0,1);
  const world = (x: number, y: number): Point => new Vector2(x,y).applyMatrix3(oracle).toArray();
  const press = world(strokePreview.stroke.paint.x1, strokePreview.stroke.paint.y1);
  const end = world(strokePreview.dragged.x1, strokePreview.dragged.y1);
  const handles = gradientHandles(stroke, matrix, 1)!;
  expect(handles.start).toEqual(press);
  const part = gradientHit(handles, press, 1);
  expect(part).toEqual({kind:"start"});
  const dragged = gradientDrag(stroke, part!, matrix, press, end, 1);
  if (dragged?.kind !== "linearGradient") throw new Error("The stroke must stay a linear gradient");
  const { y1, ...paint } = dragged;
  const { y1: expected, ...expectedPaint } = strokePreview.dragged;
  expect(y1).toBeCloseTo(expected, 12);
  expect(paint).toEqual(expectedPaint);
});

test("gradient handles match the shared fixtures",()=>{
  for(const sample of cases){
    const fill=sample.fill as unknown as Fill,matrix=sample.matrix as Matrix,press=sample.press as Point;
    const handles=gradientHandles(fill,matrix,sample.tolerance)!;
    if("handles" in sample) expect(handles).toEqual(sample.handles as never);
    const part=gradientHit(handles,press,sample.tolerance);
    expect(part,sample.name).toEqual(sample.part as never);
    expect(part&&gradientDrag(fill,part,matrix,press,sample.cursor as Point,sample.tolerance),sample.name).toEqual(sample.after as never);
  }
});

test("handle positions and stop offsets agree with three.js",()=>{
  for(const sample of cases){
    const fill=sample.fill as unknown as Extract<Fill,{kind:"linearGradient"|"radialGradient"}>,[a,b,c,d,e,f]=sample.matrix as Matrix;
    const world=new Matrix3().set(a!,c!,e!,b!,d!,f!,0,0,1);
    const handles=gradientHandles(fill,sample.matrix as Matrix,sample.tolerance)!;
    const local=fill.kind==="linearGradient"?[[fill.x1,fill.y1],[fill.x2,fill.y2]]:[[fill.cx,fill.cy],[fill.cx+fill.r,fill.cy]];
    for(const [index,handle] of [handles.start,handles.end].entries()){
      const expected=new Vector2(local[index]![0],local[index]![1]).applyMatrix3(world);
      expect(handle[0]).toBeCloseTo(expected.x,10);expect(handle[1]).toBeCloseTo(expected.y,10);
    }
    const axis=new Line3(new Vector3(...handles.start,0),new Vector3(...handles.end,0));
    for(const [index,marker] of handles.stops.entries()) expect(axis.closestPointToPointParameter(new Vector3(...marker,0),false)).toBeCloseTo(fill.stops[index]!.offset,10);
    const part=gradientHit(handles,sample.press as Point,sample.tolerance);
    const after=part&&gradientDrag(fill,part,sample.matrix as Matrix,sample.press as Point,sample.cursor as Point,sample.tolerance);
    if(!after||after.kind==="solid"||after.kind==="pattern"||!part) continue;
    if(part.kind==="stop"&&after.stops.length===fill.stops.length){
      const marker=handles.stops[part.index]!;
      const goal=new Vector3(marker[0]+sample.cursor[0]!-sample.press[0]!,marker[1]+sample.cursor[1]!-sample.press[1]!,0);
      const expected=axis.closestPointToPointParameter(goal,true);
      expect(after.stops.some(stop=>Math.abs(stop.offset-expected)<1e-10),sample.name).toBe(true);
    }
    if(part.kind==="line"){
      const expected=axis.closestPointToPointParameter(new Vector3(...(sample.cursor as Point),0),true);
      expect(after.stops.some(stop=>Math.abs(stop.offset-expected)<1e-10),sample.name).toBe(true);
    }
  }
});
