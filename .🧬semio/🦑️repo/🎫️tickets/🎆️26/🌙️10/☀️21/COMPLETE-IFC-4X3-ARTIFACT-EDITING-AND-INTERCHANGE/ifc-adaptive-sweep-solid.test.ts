/** 🧱 Exercises the real solid verifier on large synthetic closed-shell fixtures. */
import assert from "node:assert/strict";
import { expect,test } from "bun:test";
import { pathToFileURL } from "node:url";
import { BoxGeometry } from "three";
import { plugin } from "bun";
import { ifcAdaptiveSweepOverlay, kernel } from "./ifc-adaptive-sweep-overlay.ts";

const adapted=ifcAdaptiveSweepOverlay().get(kernel)!;
const anchor=" yield* sortSolidSteps(rows,(a,b)=>a.low[axis]-b.low[axis]);";
assert.equal(adapted.split(anchor).length,2);
const axes:number[]=[];
Object.assign(globalThis,{ifcSolidFixtureSweep:(axis:number)=>axes.push(axis)});
plugin({name:"ifc-adaptive-solid-fixture",setup(builder){
  builder.onLoad({filter:/🧊️boolean[\\/]🟦️[.]ts$/u},({path})=>{
    assert.equal(path,kernel);
    return {contents:adapted.replace(anchor,anchor+"globalThis.ifcSolidFixtureSweep(axis);"),loader:"ts"};
  });
}});
const { validateSolidMeshSteps, validateOwnedIfcPreviewSolidSteps } = await import(pathToFileURL(kernel).href);
type Point=[number,number,number];
type Triangle=[number,number,number];

function fixture(overlap:boolean){
  const vertices:Point[]=[],triangles:Triangle[]=[];
  const shape=new BoxGeometry(0.04,0.021,0.04);
  const position=shape.getAttribute("position"),index=shape.getIndex()!;
  try {
    for(let box=0;box<23;box++){
      const origin:Point=overlap&&box===22?[0.514,0.1+3*0.038+0.006,0.517]:[0.5,0.1+box*0.038,0.5];
      const mapped:number[]=[],local=new Map<string,number>();
      for(let at=0;at<position.count;at++){
        const point:Point=[position.getX(at)+origin[0],position.getY(at)+origin[1],position.getZ(at)+origin[2]];
        const key=point.join(":");
        let target=local.get(key);
        if(target===undefined){target=vertices.length;vertices.push(point);local.set(key,target);}
        mapped.push(target);
      }
      for(let at=0;at<index.count;at+=3){
        triangles.push([mapped[index.getX(at)]!,mapped[index.getX(at+1)]!,mapped[index.getX(at+2)]!]);
      }
    }
  } finally {shape.dispose();}
  return{vertices,triangles};
}
const drain=(steps:Iterable<unknown>)=>{for(const _ of steps){void _;}};

test("the owned IFC route validates separated shells with an adaptive sweep",()=>{
  axes.length=0;
  const mesh=fixture(false);
  expect(mesh.triangles.length).toBe(276);
  expect(()=>drain(validateSolidMeshSteps(mesh))).not.toThrow();
  expect(()=>drain(validateOwnedIfcPreviewSolidSteps(mesh))).not.toThrow();
  expect(axes).toEqual([0,1]);
});

test("the alternate sweep rejects genuine intersecting closed faces",()=>{
  axes.length=0;
  const mesh=fixture(true);
  expect(()=>drain(validateSolidMeshSteps(mesh))).toThrow("boolean-self-intersecting-solid");
  expect(()=>drain(validateOwnedIfcPreviewSolidSteps(mesh))).toThrow("boolean-self-intersecting-solid");
  expect(axes).toEqual([0,1]);
});
