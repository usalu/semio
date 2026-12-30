/** 🔬 Independently reads the indexed IFC directrix and compares its tessellated solid. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {indexed,straightBaseline} from "./ifc-sectioned-directrix-fixture.ts";
import vector from "./ifc-sectioned-directrix.json";

const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
const baseline=await straightBaseline();
const source=indexed(baseline,[2,4,1,3],"(IFCLINEINDEX((3,1)),IFCLINEINDEX((1,4,2)))");
await api.Init();
const open=(data:string)=>api.OpenModel(new TextEncoder().encode(data));

function mesh(model:number){
  const flat=api.GetFlatMesh(model,16);
  assert.equal(flat.geometries.size(),1);
  const piece=flat.geometries.get(0),part=api.GetGeometry(model,piece.geometryExpressID);
  try{
    const vertices=api.GetVertexArray(part.GetVertexData(),part.GetVertexDataSize()),indices=api.GetIndexArray(part.GetIndexData(),part.GetIndexDataSize());
    const matrix=piece.flatTransformation,points:number[][]=[];
    for(let i=0;i<vertices.length;i+=6){
      const [x,y,z]=vertices.subarray(i,i+3);
      points.push([0,1,2].map(k=>matrix[12+k]+x*matrix[k]+y*matrix[k+4]+z*matrix[k+8]));
    }
    const inSection=(point:number[])=>{const x=point[0]!-5,y=-point[2]!-7;return [0.6*x+0.8*y,-0.8*x+0.6*y,point[1]!];};
    const near=(a:number,b:number)=>Math.abs(a-b)<1e-5;
    for(const point of points){
      const [station,lateral,z]=inSection(point);
      assert.ok(station!>=2-1e-5&&station!<=8+1e-5&&lateral!>=-2-1e-5&&lateral!<=2+1e-5&&z!>=1-1e-5&&z!<=3+1e-5);
    }
    let signedVolume=0;
    for(let i=0;i<indices.length;i+=3){
      const [a,b,c]=[indices[i],indices[i+1],indices[i+2]].map(index=>points[index]!);
      const corners=[a!,b!,c!].map(inSection);
      assert.ok([[0,2],[0,8],[1,-2],[1,2],[2,1],[2,3]].some(([axis,value])=>corners.every(point=>near(point[axis!]!,value!))));
      signedVolume+=(a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6;
    }
    return {triangles:indices.length/3,volume:Math.abs(signedVolume),vertices:[...new Set(points.map(point=>point.map(value=>value.toFixed(5)).join(",")))].sort()};
  }finally{part.delete();}
}

const model=open(source),other=open(baseline);
try{
  const solid=api.GetLine(model,13),curve=api.GetLine(model,34),pointList=api.GetLine(model,44),point=api.GetLine(model,35);
  assert.equal(solid.Directrix.value,34);
  assert.equal(point.BasisCurve.value,34);
  assert.equal(point.DistanceAlong.value,2);
  assert.equal(curve.Points.value,44);
  assert.equal(curve.SelfIntersect.value,false);
  const rows:number[][]=pointList.CoordList.map((row:{value:number}[])=>row.map(entry=>entry.value));
  assert.deepEqual(rows,[vector.vertices[1],vector.vertices[3],vector.vertices[0],vector.vertices[2]]);
  const segments:number[][]=curve.Segments.map((entry:{value:number[]})=>entry.value);
  assert.deepEqual(segments,[[3,1],[1,4,2]]);
  const path=segments.flatMap((entries,index)=>index?entries.slice(1):entries).map(index=>rows[index-1]!);
  const length=path.slice(1).reduce((total,coordinate,i)=>total+Math.hypot(...coordinate.map((value,k)=>value-path[i]![k]!)),0);
  assert.equal(length,20);
  const observed=mesh(model),expected=mesh(other);
  assert.ok(expected.vertices.every(vertex=>observed.vertices.includes(vertex)));
  assert.ok(Math.abs(observed.volume-expected.volume)<1e-4);
  assert.ok(Math.abs(observed.volume-48)<1e-4);
  console.log(JSON.stringify({version:"0.0.81",schema:api.GetModelSchema(model),sha256:createHash("sha256").update(source).digest("hex"),directrix:34,pointList:44,segments,length,mesh:observed}));
}finally{api.CloseModel(model);api.CloseModel(other);api.Dispose();}
