/** 🧪 Verifies bounded pattern allocation for the mixed IFC texture painter. */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {createMixedRepeatPainter} from "./ifc-texture-mixed-repeat-cache.ts";
import source from "./ifc-texture-mixed-canvas-case.json";
import schema from "./ifc-texture-mixed-canvas-case.schema.json";

const image={width:source.width,height:source.height} as HTMLCanvasElement;
const [minU,maxU,minV,maxV]=source.bounds;
const box={minU,maxU,minV,maxV};
function context(rejectAt=0){
 const draws:number[][]=[],patterns:string[]=[],crops:number[][]=[];
 const ctx={
  canvas:{ownerDocument:{createElement:()=>({width:0,height:0,getContext:()=>({drawImage:(_image:unknown,...args:number[])=>crops.push(args)})})}},
  createPattern:(_image:HTMLCanvasElement,mode:string)=>{
   patterns.push(mode);return patterns.length===rejectAt?null:{pattern:patterns.length};
  },
  fillRect:(...args:number[])=>draws.push(args),
  save:()=>{},restore:()=>{},
 } as unknown as CanvasRenderingContext2D;
 return {ctx,draws,patterns,crops};
}

test("mixed repeat caches only required immutable strips for each owned context and axis",()=>{
 expect(new Ajv({strict:true}).validate(schema,source)).toBe(true);
 for(const axis of ["s","t"] as const){
  const first=context(),second=context();
  const paint=createMixedRepeatPainter(first.ctx,image,axis);
  const normal={minU:0,maxU:1,minV:0,maxV:1};
  expect(paint(normal)).toBe(true);
  expect(first.patterns).toEqual([axis==="s"?"repeat-x":"repeat-y"]);
  expect(first.crops).toHaveLength(0);
  expect(paint(box)).toBe(true);
  expect(paint(box)).toBe(true);
  expect(first.patterns).toEqual([axis==="s"?"repeat-x":"repeat-y","repeat","repeat"]);
  expect(first.crops).toEqual(axis==="s"?[
   [0,0,image.width,1,0,0,image.width,1],[0,image.height-1,image.width,1,0,0,image.width,1],
  ]:[
   [0,0,1,image.height,0,0,1,image.height],[image.width-1,0,1,image.height,0,0,1,image.height],
  ]);
  expect(first.draws).toHaveLength(7);
  expect(createMixedRepeatPainter(second.ctx,image,axis)(box)).toBe(true);
  expect(second.patterns).toHaveLength(3);
 }
});

test("refusal or degenerate UVs leave the drawing untouched",()=>{
 const ref=context(3),paint=createMixedRepeatPainter(ref.ctx,image,"s");
 expect(paint({...box,minU:Number.NaN})).toBe(false);
 expect(ref.patterns).toHaveLength(0);
 expect(paint(box)).toBe(false);
 expect(ref.draws).toHaveLength(0);
 expect(paint(box)).toBe(true);
 expect(ref.patterns).toHaveLength(4);
 expect(ref.draws).toHaveLength(3);
});
