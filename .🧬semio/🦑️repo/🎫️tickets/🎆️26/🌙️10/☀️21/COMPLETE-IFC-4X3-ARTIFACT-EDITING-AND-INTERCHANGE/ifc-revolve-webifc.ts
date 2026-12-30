import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {makeRevolveFixture} from "./ifc-revolve-fixture.ts";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
const source=await makeRevolveFixture("rotated-quarter"),model=api.OpenModel(Buffer.from(source));
try{
 assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
 const shape=api.GetFlatMesh(model,16),parts=[];
 for(let j=0;j<shape.geometries.size();j++){
  const p=shape.geometries.get(j),g=api.GetGeometry(model,p.geometryExpressID),v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()),m=p.flatTransformation,points:number[][]=[];
  for(let i=0;i<v.length;i+=6){const [x,y,z]=v.slice(i,i+3);points.push([0,1,2].map(k=>m[k]*x+m[4+k]*y+m[8+k]*z+m[12+k]));}
  let volume=0;for(let i=0;i<indices.length;i+=3){const [a,b,c]=[0,1,2].map(k=>points[indices[i+k]]!);volume+=(a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6;}
  const ids=new Map<string,number>(),vertices:number[][]=[],remap=points.map(point=>{const key=point.map(x=>Math.round(x/1e-5)).join(":");let id=ids.get(key);if(id===undefined){id=vertices.length;ids.set(key,id);vertices.push(point);}return id;}),edges=new Map<string,{count:number;direction:number}>();
  for(let i=0;i<indices.length;i+=3)for(let k=0;k<3;k++){const a=remap[indices[i+k]!]!,b=remap[indices[i+(k+1)%3]!]!,key=a<b?a+":"+b:b+":"+a,e=edges.get(key)??{count:0,direction:0};e.count++;e.direction+=a<b?1:-1;edges.set(key,e);}
  const nonManifold=[...edges.values()].filter(e=>e.count!==2||e.direction!==0).length;
  parts.push({triangles:indices.length/3,volume,min:[0,1,2].map(k=>Math.min(...points.map(p=>p[k]!))),max:[0,1,2].map(k=>Math.max(...points.map(p=>p[k]!))),nonManifold});g.delete();
 }
 assert.equal(parts.length,1);const part=parts[0]!;assert.equal(part.nonManifold,0);assert.ok(Math.abs(part.volume-6)<1e-5);for(const [actual,expected] of [[part.min,[9,0.5,-20.5]],[part.max,[11,3,-18]]] as const)for(let i=0;i<3;i++)assert.ok(Math.abs(actual[i]!-expected[i]!)<1e-5);console.log(JSON.stringify({sha256:createHash("sha256").update(source).digest("hex"),product:16,parts}));
}finally{api.CloseModel(model);api.Dispose();}
