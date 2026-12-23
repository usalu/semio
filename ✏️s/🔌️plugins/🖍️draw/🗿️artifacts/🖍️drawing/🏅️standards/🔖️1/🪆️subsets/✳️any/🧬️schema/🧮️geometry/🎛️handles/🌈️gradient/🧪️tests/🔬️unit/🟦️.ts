/** 🌈️ Gradient handle laws over the shared fixture, with three.js as the independent affine oracle. */
import {expect,test} from "bun:test";
import {Line3,Matrix3,Vector2,Vector3} from "three";
import {gradientDrag,gradientHandles,gradientHit,type Matrix,type Point} from "../../🟦️.ts";
import type {Fill} from "../../../../../🎨️fill/🖌️paint-model/🟦️.ts";
import cases from "../../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🌈️gradient-handles/🔣️.json";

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
    const fill=sample.fill as unknown as Exclude<Fill,{kind:"solid"}>,[a,b,c,d,e,f]=sample.matrix as Matrix;
    const world=new Matrix3().set(a!,c!,e!,b!,d!,f!,0,0,1);
    const handles=gradientHandles(fill,sample.matrix as Matrix,sample.tolerance)!;
    const local=fill.kind==="linearGradient"?[[fill.x1,fill.y1],[fill.x2,fill.y2]]:[[fill.cx,fill.cy],[fill.cx+fill.r,fill.cy]];
    for(const [index,handle] of [handles.start,handles.end].entries()){
      const expected=new Vector2(local[index]![0],local[index]![1]).applyMatrix3(world);
      expect(handle[0]).toBeCloseTo(expected.x,10);expect(handle[1]).toBeCloseTo(expected.y,10);
    }
    const axis=new Line3(new Vector3(...handles.start,0),new Vector3(...handles.end,0));
    for(const [index,marker] of handles.stops.entries()) expect(axis.closestPointToPointParameter(new Vector3(...marker,0),false)).toBeCloseTo(fill.stops[index]!.offset,10);
  }
});
