/** 🎞️ Ensures projection excludes only invisible painter work and preserves the visible order. */
import { expect,test } from "bun:test";
import Ajv from "ajv";
import {Box2,Vector2} from "three";
import { drawPreview, type Point } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import fixture from "./ifc-preview-viewport-culling-cases.json";
import schema from "./ifc-preview-viewport-culling-cases.schema.json";

const {viewport,triangles}=fixture;
function projectedFrame(repeats:number,retainSourceVertices=false){
  const positions=Array.from({length:repeats},()=>triangles.flatMap(row=>row.points as Point[])).flat();
  const indices=Array.from({length:positions.length},(_,index)=>index);
  let fillCount=0,strokeCount=0;
  const context={miterLimit:viewport.miterLimit,beginPath(){},moveTo(){},lineTo(){},closePath(){},
    fill(){fillCount++;},stroke(){strokeCount++;}} as unknown as CanvasRenderingContext2D;
  const frame={...viewport,view:{meshes:[{entityId:1,positions,indices}],center:[0,0,0] as Point,radius:1},
    camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0},selected:"1",identify:()=> "1",retainSourceVertices};
  const stream=drawPreview(context,frame,true,point=>point);
  let yields=0;
  for(let step=stream.next();;step=stream.next()){
    if(!step.done){yields++;continue;}
    return{faces:step.value,fillCount,strokeCount,yields};
  }
}
test("a conservative viewport face screen retains edge ink, crossings, and depth ties",()=>{
  expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
  const margin=2*viewport.miterLimit*viewport.pixelRatio+2;
  const screen=new Box2(new Vector2(-margin,-margin),new Vector2(viewport.width+margin,viewport.height+margin));
  const independentlyVisible=triangles.map(({points})=>screen.intersectsBox(new Box2().setFromPoints(points.map(([x,y])=>new Vector2(x,y)))));
  expect(independentlyVisible).toEqual(triangles.map(row=>row.visible));
  const output=projectedFrame(1);
  const expected=triangles.map((row,index)=>({row,index})).filter(({row})=>row.visible).sort((a,b)=>a.row.points[0]![2]!-b.row.points[0]![2]!).map(({index})=>index*3);
  expect(output.faces.map(row=>row.cornerOffset)).toEqual(expected);
  expect([output.fillCount,output.strokeCount]).toEqual([expected.length,expected.length]);
});
test("projection yields across culled work and protects precise vertex snap ownership",()=>{
  const moving=projectedFrame(150);
  expect(moving.yields).toBeGreaterThan(20);
  expect(moving.faces).toHaveLength(750);
  expect(projectedFrame(1,true).faces).toHaveLength(triangles.length);
});
