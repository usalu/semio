/** 🧪 Cross-checks each actual adaptive sweep threshold against independent bounds. */
import assert from "node:assert/strict";
import { expect,test } from "bun:test";
import Ajv from "ajv";
import { Box3, Vector3 } from "three";
import ts from "typescript";
import matrix from "./ifc-preview-sweep-cases.json";
import { ifcAdaptiveSweepOverlay, kernel } from "./ifc-adaptive-sweep-overlay.ts";

type Point = [number, number, number];
type Bounds = {low: Point;high: Point};
type Pair = [number, number];
const axisSchema={type:"array",minItems:3,maxItems:3,items:{type:"number"}} as const;
const boundsSchema={type:"object",properties:{low:axisSchema,high:axisSchema},required:["low","high"],additionalProperties:false} as const;
const schema={type:"object",properties:{version:{const:1},cases:{type:"array",minItems:1,items:{
  type:"object",properties:{id:{type:"string"},first:boundsSchema,second:boundsSchema,expected:{type:"boolean"}},
  required:["id","first","second","expected"],additionalProperties:false,
}}},required:["version","cases"],additionalProperties:false};
const eps=1e-9;

const patched=ifcAdaptiveSweepOverlay().get(kernel)!;
const mergeStart=patched.indexOf("function* sortSolidSteps"),mergeEnd=patched.indexOf("class VertexIndex",mergeStart);
const sweepStart=patched.indexOf(" yield* sortSolidSteps(rows,(a,b)=>a.low[axis]-b.low[axis]);");
const sweepEnd=patched.indexOf("const common=row(control,()=>a.ids.filter",sweepStart);
assert.ok(mergeStart>=0&&mergeEnd>mergeStart&&sweepStart>mergeEnd&&sweepEnd>sweepStart);
const compiled=ts.transpileModule(patched.slice(mergeStart,mergeEnd)+
  "function* run(rows,axis){const EPS=1e-9,result=[];"+patched.slice(sweepStart,sweepEnd)+
  "result.push([a.ordinal,b.ordinal]);}}return result;}",{compilerOptions:{target:ts.ScriptTarget.ES2024}}).outputText;
const iterate=new Function(compiled+"\nreturn run")() as (
  rows:(Bounds&{ordinal:number})[],axis:number,
)=>Generator<void,Pair[]>;
const sorted=(pairs:Pair[])=>pairs.map(([first,second])=>first+":"+second).sort();
function sweep(bounds:Bounds[],axis:number):string[]{
  const steps=iterate(bounds.map((row,ordinal)=>({...row,ordinal})),axis);
  for(;;){const result=steps.next();if(result.done)return sorted(result.value);}
}
const box=(bounds:Bounds)=>new Box3(new Vector3(...bounds.low), new Vector3(...bounds.high));
const opposingOrder=(rows:Bounds[],first:number,second:number):Pair =>
  rows[first]!.low[0] <= rows[second]!.low[0] ? [first,second] : [second,first];

test("all three sweep axes retain the neutral bounds and orientation near tolerance",()=>{
  expect(new Ajv().validate(schema,matrix)).toBe(true);
  for(const entry of matrix.cases){
    const bounds=[entry.first,entry.second] as Bounds[];
    expect(box(bounds[0]!).expandByScalar(eps).intersectsBox(box(bounds[1]!))).toBe(entry.expected);
    const expected=entry.expected?sorted([opposingOrder(bounds,0,1)]):[];
    for(const axis of [0,1,2])expect(sweep(bounds,axis)).toEqual(expected);
  }
});

test("degenerate bounds and dense overlaps agree with the Three.js pair oracle",()=>{
  let state=68194;
  const sample=()=>{state=(Math.imul(state,1664525)+1013904223)>>>0;return state%1000/1000;};
  const bounds:Bounds[]=Array.from({length:350},(_,i)=>{
    const low:Point=[i%9===0?0:sample(),sample(),i%11===0?0:sample()];
    return {low,high:low.map((value,axis)=>value+(i%7===0?0:sample()/(axis+3))) as Point};
  });
  const boxes=bounds.map(box),expected:Pair[]=[];
  for(let first=0;first<boxes.length;first++){
    const expanded=boxes[first]!.clone().expandByScalar(eps);
    for(let second=first+1;second<boxes.length;second++){
      if(expanded.intersectsBox(boxes[second]!))expected.push(opposingOrder(bounds,first,second));
    }
  }
  expect(expected.length).toBeGreaterThan(0);
  for(const axis of [0,1,2])expect(sweep(bounds,axis)).toEqual(sorted(expected));
});
